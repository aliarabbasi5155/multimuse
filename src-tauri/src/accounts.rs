//! The accounts: their list, their web views, the window layout, unread replies and the sidebar's commands.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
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

#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub login: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub color: String,
    /// The browsing profile's id (a UUID): the account's sign-in lives there.
    pub profile: String,
}

#[derive(Default)]
pub struct Shared {
    pub accounts: Mutex<Vec<Account>>,
    pub current: Mutex<Option<String>>,
    /// Our own page covers the whole window (welcome, add, edit, settings).
    pub overlay: Mutex<bool>,
    pub status: Mutex<HashMap<String, Value>>,
    pub unread: Mutex<HashMap<String, u32>>,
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
    let script = BRIDGE
        .replace("__ACCOUNT__", &serde_json::to_string(&a.id).unwrap())
        .replace("__LOGIN__", &serde_json::to_string(&a.login).unwrap());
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

/// The rail on the left, the bar on top, the current account below it. Other accounts are parked outside the
/// window instead of hidden: WebKit stops drawing hidden pages, parked ones keep running (and notify).
pub fn layout(app: &AppHandle) {
    let s = app.state::<Shared>();
    let w = main_window(app);
    let scale = w.scale_factor().unwrap_or(1.0);
    let Ok(size) = w.inner_size() else { return };
    let size = size.to_logical::<f64>(scale);
    let overlay = *s.overlay.lock().unwrap();
    let current = s.current.lock().unwrap().clone();
    let page = LogicalSize::new((size.width - RAIL).max(100.0), (size.height - BAR).max(100.0));
    let parked = LogicalPosition::new(size.width + 200.0, 0.0);

    if let Some(rail) = app.get_webview("rail") {
        let _ = rail.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = rail.set_size(LogicalSize::new(if overlay { size.width } else { RAIL }, size.height));
    }
    if let Some(bar) = app.get_webview("bar") {
        if overlay || current.is_none() {
            let _ = bar.set_position(parked);
        } else {
            let _ = bar.set_position(LogicalPosition::new(RAIL, 0.0));
            let _ = bar.set_size(LogicalSize::new(page.width, BAR));
        }
    }
    for a in s.accounts.lock().unwrap().iter() {
        let Some(view) = app.get_webview(&label(&a.id)) else { continue };
        let on_screen = !overlay && current.as_deref() == Some(a.id.as_str());
        let _ = view.set_size(page);
        let _ = view.set_position(if on_screen { LogicalPosition::new(RAIL, BAR) } else { parked });
    }
}

pub fn snapshot(app: &AppHandle) -> Value {
    let s = app.state::<Shared>();
    let accounts = s.accounts.lock().unwrap().clone();
    let current = s.current.lock().unwrap().clone();
    let status = s.status.lock().unwrap().clone();
    let unread = s.unread.lock().unwrap().clone();
    let overlay = *s.overlay.lock().unwrap();
    let settings = s.settings.lock().unwrap().clone();
    json!({
        "accounts": accounts, "current": current, "status": status, "unread": unread, "overlay": overlay,
        "settings": settings, "version": app.package_info().version.to_string(),
        "dev": settings::is_dev_build(app), "platform": std::env::consts::OS,
    })
}

/// Tells both of our pages that something changed, and refreshes the menu and the Dock badge.
pub fn changed(app: &AppHandle) {
    let total: u32 = app.state::<Shared>().unread.lock().unwrap().values().sum();
    let _ = main_window(app).set_badge_count(if total > 0 { Some(total as i64) } else { None });
    let _ = app.emit_to("rail", "changed", ());
    let _ = app.emit_to("bar", "changed", ());
}

fn clear_unread(app: &AppHandle, id: &str) {
    app.state::<Shared>().unread.lock().unwrap().remove(id);
}

pub fn select_account(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    if !s.accounts.lock().unwrap().iter().any(|a| a.id == id) {
        return;
    }
    *s.current.lock().unwrap() = Some(id.to_string());
    *s.overlay.lock().unwrap() = false;
    let _ = fs::write(data_dir(app).join("last-account"), id);
    clear_unread(app, id);
    layout(app);
    if let Some(view) = app.get_webview(&label(id)) {
        let _ = view.set_focus();
    }
    changed(app);
}

/// Moves to the next (step 1) or previous (step -1) account.
pub fn step_account(app: &AppHandle, step: i64) {
    let s = app.state::<Shared>();
    let ids: Vec<String> = s.accounts.lock().unwrap().iter().map(|a| a.id.clone()).collect();
    if ids.is_empty() {
        return;
    }
    let cur = s.current.lock().unwrap().clone();
    let i = cur.and_then(|c| ids.iter().position(|x| *x == c)).unwrap_or(0) as i64;
    let n = ids.len() as i64;
    select_account(app, &ids[((i + step) % n + n) as usize % ids.len()]);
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
    let cur = app.state::<Shared>().current.lock().unwrap().clone();
    if let Some(id) = cur {
        navigate(app, &id, action);
    }
}

/// Opens one of our full-window screens ("add", "settings", "edit:<id>") from the menu.
pub fn show_screen(app: &AppHandle, screen: &str) {
    *app.state::<Shared>().overlay.lock().unwrap() = true;
    layout(app);
    let _ = app.emit_to("rail", "screen", screen);
}

pub fn window_focus(app: &AppHandle, focused: bool) {
    let s = app.state::<Shared>();
    s.focused.store(focused, Ordering::SeqCst);
    if focused {
        let cur = s.current.lock().unwrap().clone();
        if let Some(id) = cur {
            clear_unread(app, &id);
            changed(app);
        }
    }
}

fn account_name(app: &AppHandle, id: &str) -> String {
    let list = app.state::<Shared>().accounts.lock().unwrap().clone();
    list.into_iter().find(|a| a.id == id).map(|a| a.name).unwrap_or_else(|| id.to_string())
}

/// A Muse replied in `id`: count it unless you are looking at that account, and notify.
fn on_reply(app: &AppHandle, id: &str, text: &str) {
    let s = app.state::<Shared>();
    let watching = s.focused.load(Ordering::SeqCst)
        && !*s.overlay.lock().unwrap()
        && s.current.lock().unwrap().as_deref() == Some(id);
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
pub async fn nav(app: AppHandle, action: String) {
    navigate_current(&app, &action);
}

#[tauri::command]
pub async fn overlay(app: AppHandle, open: bool) {
    *app.state::<Shared>().overlay.lock().unwrap() = open;
    layout(&app);
    changed(&app);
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
pub async fn add(app: AppHandle, name: String, login: String, note: String, color: String) -> Result<String, String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Give the account a name".into());
    }
    let s = app.state::<Shared>();
    let id = new_id(&s.accounts.lock().unwrap(), &name);
    let account = Account { id: id.clone(), name, login: login.trim().into(), note, color, profile: uuid::Uuid::new_v4().to_string() };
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
pub async fn update(app: AppHandle, id: String, name: String, login: String, note: String, color: String) -> Result<(), String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Give the account a name".into());
    }
    let s = app.state::<Shared>();
    let login_changed;
    {
        let mut list = s.accounts.lock().unwrap();
        let Some(a) = list.iter_mut().find(|a| a.id == id) else { return Err("No such account".into()) };
        login_changed = a.login != login.trim();
        a.name = name;
        a.login = login.trim().into();
        a.note = note;
        a.color = color;
        save(&app, &list);
    }
    if login_changed {
        // The bridge script carries the sign-in email; a fresh view picks up the new one.
        let a = s.accounts.lock().unwrap().iter().find(|a| a.id == id).cloned();
        if let (Some(view), Some(a)) = (app.get_webview(&label(&id)), a) {
            let _ = view.close();
            open_view(&app, &a)?;
        }
    }
    crate::refresh_menu(&app);
    layout(&app);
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
    clear_unread(&app, &id);
    if forget {
        // Sign-in, cookies and storage of that account are deleted from this computer.
        #[cfg(any(target_os = "macos", target_os = "windows"))]
        if let Ok(bytes) = profile_bytes(&account) {
            app.remove_profile(bytes).await.map_err(|e| e.to_string())?;
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        let _ = fs::remove_dir_all(data_dir(&app).join("profiles").join(&account.profile));
    }
    let next = s.accounts.lock().unwrap().first().map(|a| a.id.clone());
    {
        let mut cur = s.current.lock().unwrap();
        if cur.as_deref() == Some(id.as_str()) {
            *cur = next.clone();
        }
    }
    crate::refresh_menu(&app);
    *s.overlay.lock().unwrap() = next.is_none();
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
