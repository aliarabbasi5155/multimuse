//! The accounts: their list, their web views, the panes (one account, side by side, or a grid, with
//! dividers you can drag), unread replies, live avatars and the commands of our own pages.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use tauri::webview::{Color, DownloadEvent, NewWindowResponse, WebviewBuilder};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl};

use crate::{data_dir, main_window, settings, BAR, HOME, RAIL, SHELL};

const BRIDGE: &str = include_str!("bridge.js");
/// Muse's site expects a full browser; a bare WebKit view lacks the Safari part of the user agent.
#[cfg(target_os = "macos")]
const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/18.0 Safari/605.1.15";
pub const LAYOUTS: [(&str, &str); 3] = [("single", "One account"), ("columns", "Side by side"), ("grid", "Grid")];
/// The space between panes: the divider you drag to resize them.
const GAP: f64 = 6.0;

#[derive(Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub color: String,
    /// The browsing profile's id (a UUID): the account's sign-in lives there.
    pub profile: String,
    /// Fields of other versions, kept as they are.
    #[serde(flatten, default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub extra: serde_json::Map<String, Value>,
}

/// Which accounts are on screen and how.
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Panes {
    /// "single", "columns" or "grid".
    pub mode: String,
    /// The accounts on screen, in order: one in "single", two or more otherwise.
    pub ids: Vec<String>,
    /// The pane with focus (an index into `ids`).
    pub focus: usize,
    /// The accounts of the last split view, brought back when you leave "single" again.
    pub split: Vec<String>,
    /// Column widths and grid row heights, as shares of the space (reset when their number changes).
    pub cols: Vec<f64>,
    pub rows: Vec<f64>,
}

impl Default for Panes {
    fn default() -> Self {
        Panes { mode: "single".into(), ids: vec![], focus: 0, split: vec![], cols: vec![], rows: vec![] }
    }
}

/// Where our page draws a pane's bar (its top `bar` points) and the divider handles; the account's own page
/// fills the rest of its pane.
#[derive(Clone, Default, Serialize)]
pub struct Geometry {
    pub area: Rect,
    pub gap: f64,
    pub bar: f64,
    pub cols: Vec<f64>,
    pub rows: Vec<f64>,
    pub panes: Vec<PaneRect>,
    pub dividers: Vec<Divider>,
}

#[derive(Clone, Copy, Default, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Serialize)]
pub struct PaneRect {
    pub id: String,
    #[serde(flatten)]
    pub rect: Rect,
}

/// A divider between column `index` and the next ("cols"), or between row `index` and the next ("rows").
#[derive(Clone, Serialize)]
pub struct Divider {
    pub axis: &'static str,
    pub index: usize,
    #[serde(flatten)]
    pub rect: Rect,
}

#[derive(Default)]
pub struct Shared {
    pub accounts: Mutex<Vec<Account>>,
    pub panes: Mutex<Panes>,
    pub geometry: Mutex<Geometry>,
    /// Our own page covers the whole window (welcome, add, edit, settings).
    pub overlay: Mutex<bool>,
    pub status: Mutex<HashMap<String, Value>>,
    pub unread: Mutex<HashMap<String, u32>>,
    /// The latest frame of each account's own avatar (a data URL), mirrored live from its Muse page.
    pub avatars: Mutex<HashMap<String, String>>,
    avatar_saved: Mutex<HashSet<String>>,
    /// Compatibility problems already notified this run ("<account>:<problem>").
    compat_warned: Mutex<HashSet<String>>,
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

fn save_panes(app: &AppHandle) {
    let p = app.state::<Shared>().panes.lock().unwrap().clone();
    let _ = fs::write(data_dir(app).join("layout.json"), serde_json::to_string_pretty(&p).unwrap_or_default());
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

/// Files a Muse page offers go to the Downloads folder, with a notification when they are there.
fn download() -> impl Fn(tauri::Webview, DownloadEvent<'_>) -> bool + Send + Sync + 'static {
    let files = Mutex::new(HashMap::<String, PathBuf>::new());
    move |view, event| {
        match event {
            DownloadEvent::Requested { url, destination } => {
                // A system without a known Downloads folder (some Linux ones): the usual place.
                if let (Err(_), Ok(home), Some(name)) = (view.path().download_dir(), view.path().home_dir(), destination.file_name()) {
                    let folder = home.join("Downloads");
                    let _ = fs::create_dir_all(&folder);
                    *destination = folder.join(name);
                }
                files.lock().unwrap().insert(url.to_string(), destination.clone());
            }
            DownloadEvent::Finished { url, path, success } => {
                // macOS doesn't say where the file went; it is where we were told it would go.
                let file = files.lock().unwrap().remove(url.as_str()).or(path);
                let name = file.as_deref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "The file".into());
                let app = view.app_handle().clone();
                std::thread::spawn(move || {
                    let (title, body) = if success { ("Saved to Downloads", name) } else { ("Download failed", format!("{name} couldn't be saved.")) };
                    let _ = crate::notify::show(&app, None, title, &body);
                });
            }
            _ => {}
        }
        true
    }
}

pub fn open_view(app: &AppHandle, a: &Account) -> Result<(), String> {
    let profile = profile_bytes(a)?;
    let script = BRIDGE.replace("__ACCOUNT__", &serde_json::to_string(&a.id).unwrap());
    let handle = app.clone();
    let me = label(&a.id);
    let builder = WebviewBuilder::new(label(&a.id), WebviewUrl::External(HOME.parse().unwrap()))
        .initialization_script(&script)
        // Our own background until the page is there, instead of a white flash.
        .background_color(Color(18, 18, 20, 255))
        .on_download(download())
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

fn split(mode: &str) -> bool {
    mode != "single"
}

/// Keeps the panes valid: known accounts, each once; one pane in "single", at least two otherwise
/// (with fewer than two accounts there is only "single").
fn fix_panes(p: &mut Panes, accounts: &[Account]) {
    let known = |v: &mut Vec<String>| {
        let mut seen = HashSet::new();
        v.retain(|id| accounts.iter().any(|a| &a.id == id) && seen.insert(id.clone()));
    };
    known(&mut p.ids);
    known(&mut p.split);
    if !LAYOUTS.iter().any(|(m, _)| *m == p.mode) {
        // Layouts of older versions: stacked and three columns are now "side by side".
        p.mode = if p.ids.len() > 1 { "columns" } else { "single" }.into();
    }
    if accounts.len() < 2 {
        p.mode = "single".into();
    }
    if p.focus >= p.ids.len() {
        p.focus = 0;
    }
    if split(&p.mode) {
        for a in accounts {
            if p.ids.len() >= 2 {
                break;
            }
            if !p.ids.contains(&a.id) {
                p.ids.push(a.id.clone());
            }
        }
        p.split = p.ids.clone();
    } else {
        let keep = p.ids.get(p.focus).or(accounts.first().map(|a| &a.id)).cloned();
        p.ids = keep.into_iter().collect();
        p.focus = 0;
    }
}

/// Columns and rows of a layout with `n` panes: a grid as square as it can be, wider than tall.
fn shape(mode: &str, n: usize) -> (usize, usize) {
    match (mode, n) {
        (_, 0 | 1) => (1, 1),
        ("grid", _) => {
            let c = (n as f64).sqrt().ceil() as usize;
            (c, n.div_ceil(c))
        }
        _ => (n, 1),
    }
}

/// `n` shares that add up to 1: the saved ones when there are `n` of them, else equal shares.
fn shares(saved: &[f64], n: usize) -> Vec<f64> {
    let sum: f64 = saved.iter().sum();
    if saved.len() == n && saved.iter().all(|x| x.is_finite() && *x > 0.0) && sum > 0.0 {
        saved.iter().map(|x| x / sum).collect()
    } else {
        vec![1.0 / n as f64; n]
    }
}

/// The start and length of each track (column or row) along `len`, with a gap between them.
fn tracks(start: f64, len: f64, shares: &[f64]) -> Vec<(f64, f64)> {
    let room = (len - GAP * (shares.len() as f64 - 1.0)).max(0.0);
    let mut at = start;
    shares
        .iter()
        .map(|s| {
            let t = (at, room * s);
            at += room * s + GAP;
            t
        })
        .collect()
}

/// Lays out `ids` in `area`. In a grid the last pane of a short last row stretches to the right edge.
pub fn geometry(p: &Panes, ids: &[String], area: Rect) -> Geometry {
    let n = ids.len();
    let mut g = Geometry { area, gap: GAP, bar: BAR, ..Default::default() };
    if n == 0 {
        return g;
    }
    let (c, r) = shape(&p.mode, n);
    g.cols = shares(&p.cols, c);
    g.rows = shares(&p.rows, r);
    let xs = tracks(area.x, area.w, &g.cols);
    let ys = tracks(area.y, area.h, &g.rows);
    for (k, id) in ids.iter().enumerate() {
        let (row, col) = (k / c, k % c);
        let last_col = if k == n - 1 { c - 1 } else { col };
        let (x, _) = xs[col];
        let (ex, ew) = xs[last_col];
        let (y, h) = ys[row];
        g.panes.push(PaneRect { id: id.clone(), rect: Rect { x, y, w: ex + ew - x, h } });
    }
    for (row, (y, h)) in ys.iter().enumerate() {
        let in_row = c.min(n - row * c);
        for i in 0..in_row.saturating_sub(1) {
            g.dividers.push(Divider { axis: "cols", index: i, rect: Rect { x: xs[i + 1].0 - GAP, y: *y, w: GAP, h: *h } });
        }
    }
    for j in 0..r - 1 {
        g.dividers.push(Divider { axis: "rows", index: j, rect: Rect { x: area.x, y: ys[j + 1].0 - GAP, w: area.w, h: GAP } });
    }
    g
}

pub fn current(app: &AppHandle) -> Option<String> {
    let p = app.state::<Shared>().panes.lock().unwrap().clone();
    p.ids.get(p.focus).cloned()
}

fn visible(app: &AppHandle, id: &str) -> bool {
    app.state::<Shared>().panes.lock().unwrap().ids.iter().any(|x| x == id)
}

/// Our page (the rail, the bars, the dividers and the full-window screens) fills the window, under the accounts'
/// pages. Each account on screen gets its pane minus the bar on top; the others are parked outside the window
/// instead of hidden: WebKit stops drawing hidden pages, parked ones keep running.
pub fn layout(app: &AppHandle) {
    let s = app.state::<Shared>();
    let w = main_window(app);
    let scale = w.scale_factor().unwrap_or(1.0);
    let Ok(size) = w.inner_size() else { return };
    let mut size = size.to_logical::<f64>(scale);
    size.height -= crate::menu_height(app);
    let overlay = *s.overlay.lock().unwrap();
    let accounts = s.accounts.lock().unwrap().clone();
    let panes = {
        let mut p = s.panes.lock().unwrap();
        fix_panes(&mut p, &accounts);
        p.clone()
    };
    let area = Rect { x: RAIL, y: 0.0, w: (size.width - RAIL).max(200.0), h: size.height.max(200.0) };
    let shown: &[String] = if overlay { &[] } else { &panes.ids };
    let g = geometry(&panes, shown, area);

    if let Some(shell) = app.get_webview(SHELL) {
        let _ = shell.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = shell.set_size(LogicalSize::new(size.width, size.height));
    }
    let parked = LogicalPosition::new(size.width + 200.0, 0.0);
    let first = g.panes.first().map(|p| p.rect).unwrap_or(area);
    for a in &accounts {
        let Some(view) = app.get_webview(&label(&a.id)) else { continue };
        match g.panes.iter().find(|p| p.id == a.id) {
            Some(p) => {
                let r = p.rect;
                let _ = view.set_size(LogicalSize::new(r.w.max(100.0), (r.h - BAR).max(100.0)));
                let _ = view.set_position(LogicalPosition::new(r.x, r.y + BAR));
            }
            None => {
                let _ = view.set_size(LogicalSize::new(first.w.max(400.0), (first.h - BAR).max(300.0)));
                let _ = view.set_position(parked);
            }
        }
    }
    let _ = app.emit_to(SHELL, "geometry", g.clone());
    *s.geometry.lock().unwrap() = g;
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
    let geometry = s.geometry.lock().unwrap().clone();
    json!({
        "accounts": accounts, "current": panes.ids.get(panes.focus), "panes": panes, "geometry": geometry, "status": status,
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
    let _ = app.emit_to(SHELL, "changed", ());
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

/// After a change of the panes: lay them out again, save them, tell our page.
fn panes_changed(app: &AppHandle) {
    *app.state::<Shared>().overlay.lock().unwrap() = false;
    clear_visible(app);
    layout(app);
    save_panes(app);
    changed(app);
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
    panes_changed(app);
    if let Some(view) = app.get_webview(&label(id)) {
        let _ = view.set_focus();
    }
}

/// Puts an account on screen next to the others ("single" becomes "side by side").
pub fn add_to_screen(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    if !s.accounts.lock().unwrap().iter().any(|a| a.id == id) {
        return;
    }
    {
        let mut p = s.panes.lock().unwrap();
        if !p.ids.iter().any(|x| x == id) {
            if !split(&p.mode) {
                p.mode = "columns".into();
            }
            p.ids.push(id.to_string());
        }
        p.focus = p.ids.iter().position(|x| x == id).unwrap_or(0);
    }
    panes_changed(app);
    crate::refresh_menu(app);
}

/// Takes an account off the screen; with one left, the view becomes "single".
pub fn remove_from_screen(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    {
        let mut p = s.panes.lock().unwrap();
        let Some(i) = p.ids.iter().position(|x| x == id) else { return };
        if p.ids.len() < 2 {
            return;
        }
        p.ids.remove(i);
        if p.focus >= i && p.focus > 0 {
            p.focus -= 1;
        }
        if p.ids.len() < 2 {
            p.mode = "single".into();
            p.focus = 0;
        }
    }
    panes_changed(app);
    crate::refresh_menu(app);
}

/// Only this account on screen.
pub fn show_only(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    {
        let mut p = s.panes.lock().unwrap();
        if let Some(i) = p.ids.iter().position(|x| x == id) {
            p.focus = i;
        }
    }
    set_layout(app, "single");
    select_account(app, id);
    crate::refresh_menu(app);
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
        save_panes(app);
        changed(app);
    }
}

/// Switches the layout. Leaving "single" brings back the accounts of the last split view (all accounts the first
/// time), with the account on screen among them; going to "single" keeps the account with focus.
pub fn set_layout(app: &AppHandle, mode: &str) {
    if !LAYOUTS.iter().any(|(m, _)| *m == mode) {
        return;
    }
    let s = app.state::<Shared>();
    let accounts = s.accounts.lock().unwrap().clone();
    {
        let mut p = s.panes.lock().unwrap();
        let cur = p.ids.get(p.focus).cloned();
        if split(mode) && !split(&p.mode) {
            let mut ids = p.split.clone();
            ids.retain(|id| accounts.iter().any(|a| &a.id == id));
            if ids.len() < 2 {
                ids = accounts.iter().map(|a| a.id.clone()).collect();
            }
            if let Some(c) = &cur {
                if !ids.contains(c) {
                    ids.insert(0, c.clone());
                }
            }
            p.focus = cur.and_then(|c| ids.iter().position(|x| *x == c)).unwrap_or(0);
            p.ids = ids;
        } else if !split(mode) && split(&p.mode) {
            p.split = p.ids.clone();
        }
        p.mode = mode.to_string();
    }
    panes_changed(app);
}

/// New sizes for the columns or the grid's rows (shares of the space, from dragging a divider; empty: equal).
/// Saved when the drag ends.
pub fn resize(app: &AppHandle, axis: &str, sizes: Vec<f64>, done: bool) {
    let s = app.state::<Shared>();
    {
        let mut p = s.panes.lock().unwrap();
        let sizes = if sizes.iter().all(|x| x.is_finite() && *x > 0.0) { sizes } else { vec![] };
        match axis {
            "cols" => p.cols = sizes,
            "rows" => p.rows = sizes,
            _ => return,
        }
    }
    layout(app);
    if done {
        save_panes(app);
    }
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
    let _ = app.emit_to(SHELL, "screen", screen);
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
        let _ = crate::notify::show(app, Some(id), &account_name(app, id), &body);
    }
}

/// Muse changed its page so that something MultiMuse relies on is gone (the page reports it, see bridge.js):
/// one notification per account and problem in each run; Settings shows it too.
fn check_compat(app: &AppHandle, id: &str, status: &Value) {
    let Some(c) = status.get("compat") else { return };
    let problem = if c["replies"] == "broken" {
        "replies"
    } else if c["state"] == "unknown" {
        "state"
    } else {
        return;
    };
    if !app.state::<Shared>().compat_warned.lock().unwrap().insert(format!("{id}:{problem}")) {
        return;
    }
    let name = account_name(app, id);
    let body = if problem == "replies" {
        format!("Muse changed its site: MultiMuse can't spot new replies in {name} for now, so they bring no notification. An update of MultiMuse fixes this.")
    } else {
        format!("Muse changed its site: MultiMuse can't tell whether {name} is signed in. An update of MultiMuse fixes this.")
    };
    let _ = crate::notify::show(app, Some(id), "MultiMuse needs an update", &body);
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
    let _ = app.emit_to(SHELL, "avatar", payload);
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

/// What a pane's menu or the rail asks for one account: "add" (to the screen), "remove" (from it), "only".
#[tauri::command]
pub async fn pane(app: AppHandle, id: String, action: String) {
    match action.as_str() {
        "add" => add_to_screen(&app, &id),
        "remove" => remove_from_screen(&app, &id),
        "only" => show_only(&app, &id),
        _ => {}
    }
}

#[tauri::command]
pub async fn resize_panes(app: AppHandle, axis: String, sizes: Vec<f64>, done: bool) {
    resize(&app, &axis, sizes, done);
}

/// A test notification. Where macOS shows notifications only while MultiMuse is not in front, it comes after a few
/// seconds (switch to another app meanwhile) and the answer says so ("later").
#[tauri::command]
pub async fn test_notification(app: AppHandle) -> Result<String, String> {
    if crate::notify::legacy() {
        // macOS shows these only while MultiMuse is not the app in front: send it the moment you switch away.
        // The button was just clicked, so the window is in use (its focus event may not have come yet).
        app.state::<Shared>().focused.store(true, Ordering::SeqCst);
        let app2 = app.clone();
        std::thread::spawn(move || {
            let s = app2.state::<Shared>();
            for _ in 0..240 {
                if !s.focused.load(Ordering::SeqCst) {
                    std::thread::sleep(std::time::Duration::from_millis(400));
                    let _ = crate::notify::show(&app2, None, "MultiMuse", "Notifications work. You get one like this when a Muse replies in an account you aren't looking at.");
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(250));
            }
        });
        return Ok("later".into());
    }
    crate::notify::show(
        &app,
        None,
        "MultiMuse",
        "Notifications work. You get one like this when a Muse replies in an account you aren't looking at.",
    )
    .map(|_| "now".into())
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
    let account = Account { id: id.clone(), name, color, profile: uuid::Uuid::new_v4().to_string(), extra: Default::default() };
    open_view(&app, &account)?;
    {
        let mut list = s.accounts.lock().unwrap();
        list.push(account);
        save(&app, &list);
    }
    crate::refresh_menu(&app);
    let split_view = split(&s.panes.lock().unwrap().mode);
    if split_view {
        add_to_screen(&app, &id);
    } else {
        select_account(&app, &id);
    }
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
    save_panes(&app);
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
            check_compat(&app, &account, &payload);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn panes(mode: &str, n: usize) -> (Panes, Vec<String>) {
        let ids: Vec<String> = (0..n).map(|i| format!("a{i}")).collect();
        (Panes { mode: mode.into(), ids: ids.clone(), ..Default::default() }, ids)
    }
    const AREA: Rect = Rect { x: 76.0, y: 0.0, w: 1206.0, h: 800.0 };

    #[test]
    fn grid_shapes() {
        assert_eq!(shape("grid", 2), (2, 1));
        assert_eq!(shape("grid", 3), (2, 2));
        assert_eq!(shape("grid", 5), (3, 2));
        assert_eq!(shape("grid", 7), (3, 3));
        assert_eq!(shape("columns", 5), (5, 1));
        assert_eq!(shape("single", 1), (1, 1));
    }

    #[test]
    fn columns_fill_the_width() {
        let (p, ids) = panes("columns", 3);
        let g = geometry(&p, &ids, AREA);
        assert_eq!(g.panes.len(), 3);
        assert_eq!(g.dividers.len(), 2);
        let last = g.panes[2].rect;
        assert!((last.x + last.w - (AREA.x + AREA.w)).abs() < 1e-6);
        assert!((g.panes[0].rect.w - (1206.0 - 2.0 * GAP) / 3.0).abs() < 1e-6);
    }

    #[test]
    fn the_last_pane_of_a_short_grid_row_stretches() {
        let (p, ids) = panes("grid", 3);
        let g = geometry(&p, &ids, AREA);
        assert!((g.panes[2].rect.w - AREA.w).abs() < 1e-6);
        // One column divider in the top row, one row divider; none crosses the wide pane.
        assert_eq!(g.dividers.iter().filter(|d| d.axis == "cols").count(), 1);
        assert_eq!(g.dividers.iter().filter(|d| d.axis == "rows").count(), 1);
    }

    #[test]
    fn saved_sizes_apply_only_when_they_fit() {
        let (mut p, ids) = panes("columns", 2);
        p.cols = vec![3.0, 1.0];
        let g = geometry(&p, &ids, AREA);
        assert!((g.panes[0].rect.w / g.panes[1].rect.w - 3.0).abs() < 1e-6);
        p.cols = vec![1.0, 1.0, 1.0];
        let g = geometry(&p, &ids, AREA);
        assert!((g.panes[0].rect.w - g.panes[1].rect.w).abs() < 1e-6);
    }

    #[test]
    fn old_layouts_and_too_few_accounts_are_fixed() {
        let accounts: Vec<Account> = (0..3)
            .map(|i| Account { id: format!("a{i}"), name: format!("A{i}"), color: String::new(), profile: String::new(), extra: Default::default() })
            .collect();
        let mut p = Panes { mode: "three".into(), ids: vec!["a0".into(), "a1".into(), "a2".into()], ..Default::default() };
        fix_panes(&mut p, &accounts);
        assert_eq!(p.mode, "columns");
        assert_eq!(p.ids.len(), 3);
        let mut p = Panes { mode: "grid".into(), ids: vec!["a1".into(), "gone".into()], ..Default::default() };
        fix_panes(&mut p, &accounts);
        assert_eq!(p.ids, vec!["a1".to_string(), "a0".to_string()]);
        let mut p = Panes { mode: "columns".into(), ids: vec!["a0".into(), "a1".into()], focus: 1, ..Default::default() };
        fix_panes(&mut p, &accounts[..1]);
        assert_eq!((p.mode.as_str(), p.ids.len()), ("single", 1));
    }
}
