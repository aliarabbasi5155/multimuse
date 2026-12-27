//! The accounts: their list, their web views, the panes (one account, side by side, stacked, three, grid),
//! unread replies, live avatars and the commands of our own pages.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use tauri::webview::{NewWindowResponse, WebviewBuilder};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl};
use tauri_plugin_notification::NotificationExt;

use crate::{data_dir, main_window, settings, BAR, HOME, RAIL};

const BRIDGE: &str = include_str!("bridge.js");
/// Muse's site expects a full browser; a bare WebKit view lacks the Safari part of the user agent.
#[cfg(target_os = "macos")]
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
/// The most panes on screen at once (the grid).
pub const MAX_PANES: usize = 4;
pub const LAYOUTS: [(&str, &str); 5] =
    [("single", "One account"), ("columns", "Side by side"), ("rows", "Stacked"), ("three", "Three columns"), ("grid", "Grid of four")];

#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: String,
    /// The browsing profile's id (a UUID): the account's sign-in lives there.
    pub profile: String,
}

/// Which accounts are on screen and how: the layout, the account in each pane, the pane with focus.
#[derive(Clone, Serialize, Deserialize)]
pub struct Panes {
    pub mode: String,
    pub ids: Vec<String>,
    pub focus: usize,
}

impl Default for Panes {
    fn default() -> Self {
        Panes { mode: "single".into(), ids: vec![], focus: 0 }
    }
}

#[derive(Default)]
pub struct Shared {
    pub accounts: Mutex<Vec<Account>>,
    pub panes: Mutex<Panes>,
    /// Our own page covers the whole window (welcome, add, edit, settings).
    pub overlay: Mutex<bool>,
    pub status: Mutex<HashMap<String, Value>>,
    pub unread: Mutex<HashMap<String, u32>>,
    /// The latest frame of each account's own avatar (a data URL), mirrored live from its Muse page.
    pub avatars: Mutex<HashMap<String, String>>,
    avatar_saved: Mutex<HashSet<String>>,
    pub focused: AtomicBool,
    pub waiting: Mutex<HashMap<u64, mpsc::Sender<Value>>>,
    pub next: AtomicU64,
    pub settings: Mutex<settings::Settings>,
}

pub fn label(id: &str) -> String {
    format!("acct-{id}")
}

pub fn load(app: &AppHandle) -> Vec<Account> {
    fs::read_to_string(data_dir(app).join("accounts.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(app: &AppHandle, accounts: &[Account]) {
    let _ = fs::write(data_dir(app).join("accounts.json"), serde_json::to_string_pretty(accounts).unwrap_or_default());
}

pub fn load_panes(app: &AppHandle) -> Panes {
    fs::read_to_string(data_dir(app).join("layout.json")).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}

fn save_panes(app: &AppHandle, p: &Panes) {
    let _ = fs::write(data_dir(app).join("layout.json"), serde_json::to_string_pretty(p).unwrap_or_default());
}

/// Saved avatars (one still frame each) so the rail shows them right away at the next start.
pub fn load_avatars(app: &AppHandle, list: &[Account]) -> HashMap<String, String> {
    list.iter()
        .filter_map(|a| fs::read_to_string(data_dir(app).join("avatars").join(format!("{}.txt", a.id))).ok().map(|d| (a.id.clone(), d)))
        .collect()
}

fn is_meta_site(host: Option<&str>) -> bool {
    let Some(host) = host else { return false };
    ["muse.ai", "meta.com", "facebook.com", "fbcdn.net", "instagram.com", "whatsapp.com"]
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

fn profile_bytes(a: &Account) -> Result<[u8; 16], String> {
    uuid::Uuid::parse_str(&a.profile).map(|u| *u.as_bytes()).map_err(|e| format!("{}: bad profile id: {e}", a.name))
}

pub fn open_view(app: &AppHandle, a: &Account) -> Result<(), String> {
    let profile = profile_bytes(a)?;
    let script = BRIDGE.replace("__ACCOUNT__", &serde_json::to_string(&a.id).unwrap());
    let handle = app.clone();
    let me = label(&a.id);
    let builder = WebviewBuilder::new(label(&a.id), WebviewUrl::External(HOME.parse().unwrap()))
        .initialization_script(&script)
        // Pop-ups: Meta's own pages (sign-in) open in place; other sites in the system browser.
        .on_new_window(move |url, _| {
            if is_meta_site(url.host_str()) {
                if let Some(view) = handle.get_webview(&me) {
                    let _ = view.navigate(url);
                }
            } else if matches!(url.scheme(), "http" | "https") {
                let _ = open::that_detached(url.as_str());
            }
            NewWindowResponse::Deny
        });
    // Each account's cookies and storage in its own profile.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    let builder = builder.profile_identifier(profile);
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let builder = builder.data_directory(data_dir(app).join("profiles").join(&a.profile));
    #[cfg(target_os = "macos")]
    let builder = builder.user_agent(USER_AGENT);
    let _ = profile;
    main_window(app)
        .add_child(builder, LogicalPosition::new(-20000.0, 0.0), LogicalSize::new(800.0, 600.0))
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn pane_count(mode: &str) -> usize {
    match mode {
        "columns" | "rows" => 2,
        "three" => 3,
        "grid" => 4,
        _ => 1,
    }
}

/// Keeps the panes valid: as many as the layout has (at most one per account), each a different account.
fn fix_panes(p: &mut Panes, accounts: &[Account]) {
    let n = pane_count(&p.mode).min(accounts.len().max(1));
    let mut seen = HashSet::new();
    p.ids.retain(|id| accounts.iter().any(|a| &a.id == id) && seen.insert(id.clone()));
    for a in accounts {
        if p.ids.len() >= n {
            break;
        }
        if !p.ids.contains(&a.id) {
            p.ids.push(a.id.clone());
        }
    }
    p.ids.truncate(n);
    if p.focus >= p.ids.len() {
        p.focus = 0;
    }
}

pub fn current(app: &AppHandle) -> Option<String> {
    let p = app.state::<Shared>().panes.lock().unwrap().clone();
    p.ids.get(p.focus).cloned()
}

fn visible(app: &AppHandle, id: &str) -> bool {
    app.state::<Shared>().panes.lock().unwrap().ids.iter().any(|x| x == id)
}

/// The rail on the left; the panes share the rest, each with its own bar on top. Accounts not on screen are
/// parked outside the window instead of hidden: WebKit stops drawing hidden pages, parked ones keep running.
pub fn layout(app: &AppHandle) {
    let s = app.state::<Shared>();
    let w = main_window(app);
    let scale = w.scale_factor().unwrap_or(1.0);
    let Ok(size) = w.inner_size() else { return };
    let size = size.to_logical::<f64>(scale);
    let overlay = *s.overlay.lock().unwrap();
    let accounts = s.accounts.lock().unwrap().clone();
    let panes = {
        let mut p = s.panes.lock().unwrap();
        fix_panes(&mut p, &accounts);
        p.clone()
    };
    let parked = LogicalPosition::new(size.width + 200.0, 0.0);
    let (aw, ah) = ((size.width - RAIL).max(200.0), size.height.max(200.0));
    let n = if overlay { 0 } else { panes.ids.len() };
    const GAP: f64 = 1.0;
    let rect = |i: usize| -> (f64, f64, f64, f64) {
        match (panes.mode.as_str(), n) {
            (_, 1) => (RAIL, 0.0, aw, ah),
            ("rows", _) => {
                let h = (ah - GAP) / 2.0;
                (RAIL, i as f64 * (h + GAP), aw, h)
            }
            ("grid", _) => {
                let (cols, rows) = (2.0, if n > 2 { 2.0 } else { 1.0 });
                let (cw, rh) = ((aw - GAP) / cols, (ah - GAP * (rows - 1.0)) / rows);
                (RAIL + (i % 2) as f64 * (cw + GAP), (i / 2) as f64 * (rh + GAP), cw, rh)
            }
            _ => {
                let cw = (aw - GAP * (n as f64 - 1.0)) / n as f64;
                (RAIL + i as f64 * (cw + GAP), 0.0, cw, ah)
            }
        }
    };

    if let Some(rail) = app.get_webview("rail") {
        let _ = rail.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = rail.set_size(LogicalSize::new(if overlay { size.width } else { RAIL }, size.height));
    }
    for i in 0..MAX_PANES {
        let Some(bar) = app.get_webview(&format!("bar-{i}")) else { continue };
        if i < n {
            let (x, y, w, _) = rect(i);
            let _ = bar.set_position(LogicalPosition::new(x, y));
            let _ = bar.set_size(LogicalSize::new(w, BAR));
        } else {
            let _ = bar.set_position(parked);
        }
    }
    for a in &accounts {
        let Some(view) = app.get_webview(&label(&a.id)) else { continue };
        match panes.ids.iter().position(|x| *x == a.id).filter(|i| *i < n) {
            Some(i) => {
                let (x, y, w, h) = rect(i);
                let _ = view.set_size(LogicalSize::new(w, (h - BAR).max(100.0)));
                let _ = view.set_position(LogicalPosition::new(x, y + BAR));
            }
            None => {
                let (_, _, w, h) = rect(0);
                let _ = view.set_size(LogicalSize::new(w.max(400.0), (h - BAR).max(300.0)));
                let _ = view.set_position(parked);
            }
        }
    }
    save_panes(app, &panes);
}

pub fn snapshot(app: &AppHandle) -> Value {
    let s = app.state::<Shared>();
    let accounts = s.accounts.lock().unwrap().clone();
    let panes = s.panes.lock().unwrap().clone();
    let status = s.status.lock().unwrap().clone();
    let unread = s.unread.lock().unwrap().clone();
    let avatars = s.avatars.lock().unwrap().clone();
    let overlay = *s.overlay.lock().unwrap();
    let settings = s.settings.lock().unwrap().clone();
    json!({
        "accounts": accounts, "current": panes.ids.get(panes.focus), "panes": panes, "status": status,
        "unread": unread, "avatars": avatars, "overlay": overlay, "settings": settings,
        "layouts": LAYOUTS.iter().map(|(id, name)| json!({ "id": id, "name": name })).collect::<Vec<_>>(),
        "version": app.package_info().version.to_string(), "dev": settings::is_dev_build(app),
        "platform": std::env::consts::OS,
    })
}

/// Tells our pages that something changed, and refreshes the Dock badge.
pub fn changed(app: &AppHandle) {
    let total: u32 = app.state::<Shared>().unread.lock().unwrap().values().sum();
    let _ = main_window(app).set_badge_count(if total > 0 { Some(total as i64) } else { None });
    let _ = app.emit_to("rail", "changed", ());
    for i in 0..MAX_PANES {
        let _ = app.emit_to(format!("bar-{i}").as_str(), "changed", ());
    }
}

/// Clears the unread count of every account on screen (when you are looking at the window).
fn clear_visible(app: &AppHandle) {
    let s = app.state::<Shared>();
    let ids = s.panes.lock().unwrap().ids.clone();
    let mut unread = s.unread.lock().unwrap();
    for id in ids {
        unread.remove(&id);
    }
}

/// Shows an account: focuses its pane if it is on screen, otherwise puts it in the pane with focus.
pub fn select_account(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    if !s.accounts.lock().unwrap().iter().any(|a| a.id == id) {
        return;
    }
    {
        let mut p = s.panes.lock().unwrap();
        match p.ids.iter().position(|x| x == id) {
            Some(i) => p.focus = i,
            None => {
                let f = p.focus;
                if f < p.ids.len() {
                    p.ids[f] = id.to_string();
                } else {
                    p.ids.push(id.to_string());
                    p.focus = p.ids.len() - 1;
                }
            }
        }
    }
    *s.overlay.lock().unwrap() = false;
    clear_visible(app);
    layout(app);
    if let Some(view) = app.get_webview(&label(id)) {
        let _ = view.set_focus();
    }
    changed(app);
}

/// The pane with this account gets the focus (you clicked into it), without moving anything.
fn focus_account(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    let moved = {
        let mut p = s.panes.lock().unwrap();
        match p.ids.iter().position(|x| x == id) {
            Some(i) if i != p.focus => {
                p.focus = i;
                true
            }
            _ => false,
        }
    };
    if moved {
        changed(app);
    }
}

pub fn set_layout(app: &AppHandle, mode: &str) {
    if !LAYOUTS.iter().any(|(m, _)| *m == mode) {
        return;
    }
    app.state::<Shared>().panes.lock().unwrap().mode = mode.to_string();
    *app.state::<Shared>().overlay.lock().unwrap() = false;
    layout(app);
    clear_visible(app);
    changed(app);
}

/// Moves to the next (step 1) or previous (step -1) account.
pub fn step_account(app: &AppHandle, step: i64) {
    let ids: Vec<String> = app.state::<Shared>().accounts.lock().unwrap().iter().map(|a| a.id.clone()).collect();
    if ids.is_empty() {
        return;
    }
    let i = current(app).and_then(|c| ids.iter().position(|x| *x == c)).unwrap_or(0) as i64;
    let n = ids.len() as i64;
    select_account(app, &ids[((i + step) % n + n) as usize]);
}

pub fn select_index(app: &AppHandle, i: usize) {
    let id = app.state::<Shared>().accounts.lock().unwrap().get(i).map(|a| a.id.clone());
    if let Some(id) = id {
        select_account(app, &id);
    }
}

pub fn navigate(app: &AppHandle, id: &str, action: &str) {
    let Some(view) = app.get_webview(&label(id)) else { return };
    let _ = match action {
        "back" => view.eval("history.back()"),
        "forward" => view.eval("history.forward()"),
        "reload" => view.reload(),
        _ => view.navigate(HOME.parse().unwrap()),
    };
}

pub fn navigate_current(app: &AppHandle, action: &str) {
    if let Some(id) = current(app) {
        navigate(app, &id, action);
    }
}

/// Opens one of our full-window screens ("add", "settings", "edit:<id>").
pub fn show_screen(app: &AppHandle, screen: &str) {
    *app.state::<Shared>().overlay.lock().unwrap() = true;
    layout(app);
    let _ = app.emit_to("rail", "screen", screen);
}

pub fn window_focus(app: &AppHandle, focused: bool) {
    app.state::<Shared>().focused.store(focused, Ordering::SeqCst);
    if focused {
        clear_visible(app);
        changed(app);
    }
}

fn account_name(app: &AppHandle, id: &str) -> String {
    let list = app.state::<Shared>().accounts.lock().unwrap().clone();
    list.into_iter().find(|a| a.id == id).map(|a| a.name).unwrap_or_else(|| id.to_string())
}

/// A Muse replied in `id`: count it unless that account is on screen while you use the window, and notify.
fn on_reply(app: &AppHandle, id: &str, text: &str) {
    let s = app.state::<Shared>();
    let watching = s.focused.load(Ordering::SeqCst) && !*s.overlay.lock().unwrap() && visible(app, id);
    if watching {
        return;
    }
    *s.unread.lock().unwrap().entry(id.to_string()).or_insert(0) += 1;
    changed(app);
    let st = s.settings.lock().unwrap().clone();
    if st.notifications {
        let body = if st.notification_preview && !text.trim().is_empty() {
            text.chars().take(160).collect::<String>()
        } else {
            "New reply".to_string()
        };
        let _ = app.notification().builder().title(account_name(app, id)).body(body).show();
    }
}

/// A new frame of the account's own avatar: shown live in the rail and the bars; the first one of each run is
/// kept on disk for the next start.
fn on_avatar(app: &AppHandle, id: &str, img: &str) {
    if !img.starts_with("data:image/") || img.len() > 200_000 {
        return;
    }
    let s = app.state::<Shared>();
    s.avatars.lock().unwrap().insert(id.to_string(), img.to_string());
    if s.avatar_saved.lock().unwrap().insert(id.to_string()) {
        let dir = data_dir(app).join("avatars");
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join(format!("{id}.txt")), img);
    }
    let payload = json!({ "account": id, "img": img });
    let _ = app.emit_to("rail", "avatar", payload.clone());
    for i in 0..MAX_PANES {
        let _ = app.emit_to(format!("bar-{i}").as_str(), "avatar", payload.clone());
    }
}

// ---- commands for our own pages (capabilities/ui.json) ----

#[tauri::command]
pub fn state(app: AppHandle) -> Value {
    snapshot(&app)
}

#[tauri::command]
pub async fn select(app: AppHandle, id: String) {
    select_account(&app, &id);
}

#[tauri::command]
pub async fn nav(app: AppHandle, action: String, id: Option<String>) {
    match id {
        Some(id) => navigate(&app, &id, &action),
        None => navigate_current(&app, &action),
    }
}

#[tauri::command]
pub async fn overlay(app: AppHandle, open: bool) {
    *app.state::<Shared>().overlay.lock().unwrap() = open;
    layout(&app);
    changed(&app);
}

#[tauri::command]
pub async fn layout_mode(app: AppHandle, mode: String) {
    set_layout(&app, &mode);
    crate::refresh_menu(&app);
}

#[tauri::command]
pub async fn focus_pane(app: AppHandle, index: usize) {
    let id = app.state::<Shared>().panes.lock().unwrap().ids.get(index).cloned();
    if let Some(id) = id {
        select_account(&app, &id);
    }
}

fn new_id(list: &[Account], name: &str) -> String {
    let base: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let base = if base.trim_matches('-').is_empty() { "account".to_string() } else { base };
    let mut id = base.clone();
    let mut n = 2;
    while list.iter().any(|a| a.id == id) {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

#[tauri::command]
pub async fn add(app: AppHandle, name: String, color: String) -> Result<String, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Give the account a name".into());
    }
    let s = app.state::<Shared>();
    let id = new_id(&s.accounts.lock().unwrap(), &name);
    let account = Account { id: id.clone(), name, color, profile: uuid::Uuid::new_v4().to_string() };
    open_view(&app, &account)?;
    {
        let mut list = s.accounts.lock().unwrap();
        list.push(account);
        save(&app, &list);
    }
    crate::refresh_menu(&app);
    select_account(&app, &id);
    Ok(id)
}

#[tauri::command]
pub async fn update(app: AppHandle, id: String, name: String, color: String) -> Result<(), String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Give the account a name".into());
    }
    let s = app.state::<Shared>();
    {
        let mut list = s.accounts.lock().unwrap();
        let Some(a) = list.iter_mut().find(|a| a.id == id) else { return Err("No such account".into()) };
        a.name = name;
        a.color = color;
        save(&app, &list);
    }
    crate::refresh_menu(&app);
    changed(&app);
    Ok(())
}

#[tauri::command]
pub async fn remove(app: AppHandle, id: String, forget: bool) -> Result<(), String> {
    let s = app.state::<Shared>();
    let account = {
        let mut list = s.accounts.lock().unwrap();
        let Some(i) = list.iter().position(|a| a.id == id) else { return Err("No such account".into()) };
        let a = list.remove(i);
        save(&app, &list);
        a
    };
    if let Some(view) = app.get_webview(&label(&id)) {
        let _ = view.close();
    }
    s.status.lock().unwrap().remove(&id);
    s.unread.lock().unwrap().remove(&id);
    s.avatars.lock().unwrap().remove(&id);
    let _ = fs::remove_file(data_dir(&app).join("avatars").join(format!("{id}.txt")));
    if forget {
        // Sign-in, cookies and storage of that account are deleted from this computer.
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        if let Ok(bytes) = profile_bytes(&account) {
            app.remove_profile(bytes).await.map_err(|e| e.to_string())?;
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = fs::remove_dir_all(data_dir(&app).join("profiles").join(&account.profile));
    }
    let empty = s.accounts.lock().unwrap().is_empty();
    crate::refresh_menu(&app);
    *s.overlay.lock().unwrap() = empty;
    layout(&app);
    changed(&app);
    Ok(())
}

#[tauri::command]
pub async fn reorder(app: AppHandle, ids: Vec<String>) {
    let s = app.state::<Shared>();
    {
        let mut list = s.accounts.lock().unwrap();
        list.sort_by_key(|a| ids.iter().position(|x| *x == a.id).unwrap_or(usize::MAX));
        save(&app, &list);
    }
    crate::refresh_menu(&app);
    changed(&app);
}

#[tauri::command]
pub async fn save_settings(app: AppHandle, value: settings::Settings) {
    settings::save(&app, &value);
    *app.state::<Shared>().settings.lock().unwrap() = value;
    changed(&app);
}

#[tauri::command]
pub async fn open_link(url: String) {
    if url.starts_with("https://") {
        let _ = open::that_detached(url);
    }
}

// ---- the one command Muse pages may call (capabilities/muse.json) ----

#[tauri::command]
pub fn report(app: AppHandle, account: String, kind: String, payload: Value) {
    let s = app.state::<Shared>();
    match kind.as_str() {
        "eval" => {
            let id = payload.get("id").and_then(Value::as_u64).unwrap_or(u64::MAX);
            if let Some(tx) = s.waiting.lock().unwrap().remove(&id) {
                let _ = tx.send(payload);
            }
        }
        "status" => {
            s.status.lock().unwrap().insert(account, payload);
            changed(&app);
        }
        "reply" => {
            let text = payload.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            on_reply(&app, &account, &text);
        }
        "avatar" => {
            if let Some(img) = payload.get("img").and_then(Value::as_str) {
                on_avatar(&app, &account, img);
            }
        }
        "focus" => focus_account(&app, &account),
        "open" => {
            if let Some(url) = payload.get("url").and_then(Value::as_str) {
                if url.starts_with("https://") || url.starts_with("http://") {
                    let _ = open::that_detached(url);
                }
            }
        }
        _ => {}
    }
}
