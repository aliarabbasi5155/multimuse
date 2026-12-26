//! MultiMuse: several Muse accounts in one window. Each account is a web view of https://muse.ai
//! with its own browsing profile (cookies, storage), so every account stays signed in on its own.
//! The sidebar (our own page) switches between them; hidden accounts keep running.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tauri::webview::WebviewBuilder;
use tauri::window::{Window, WindowBuilder};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl, WindowEvent};

const NARROW: f64 = 76.0;
const WIDE: f64 = 300.0;
const HOME: &str = "https://muse.ai/";
/// Control API ports (127.0.0.1 only, token required): the dev build ("MultiMuse Dev", identifier ending in
/// `.dev`, where the API is on) and the public app (off unless turned on in settings.json).
const DEV_CONTROL_PORT: u16 = 8160;
const APP_CONTROL_PORT: u16 = 8162;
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

#[derive(Clone, Serialize, Deserialize)]
pub struct Settings {
    pub control_api: bool,
    pub control_port: u16,
}

fn is_dev_build(app: &AppHandle) -> bool {
    app.config().identifier.ends_with(".dev")
}

fn load_settings(app: &AppHandle) -> Settings {
    let path = data_dir(app).join("settings.json");
    if let Some(s) = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()) {
        return s;
    }
    let dev = is_dev_build(app);
    let s = Settings { control_api: dev, control_port: if dev { DEV_CONTROL_PORT } else { APP_CONTROL_PORT } };
    let _ = fs::write(&path, serde_json::to_string_pretty(&s).unwrap_or_default());
    s
}

#[derive(Default)]
struct Shared {
    accounts: Mutex<Vec<Account>>,
    current: Mutex<Option<String>>,
    wide: Mutex<bool>,
    status: Mutex<HashMap<String, Value>>,
    waiting: Mutex<HashMap<u64, mpsc::Sender<Value>>>,
    next: AtomicU64,
}

fn data_dir(app: &AppHandle) -> PathBuf {
    let dir = app.path().app_config_dir().expect("no config folder");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn load_accounts(app: &AppHandle) -> Vec<Account> {
    fs::read_to_string(data_dir(app).join("accounts.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_accounts(app: &AppHandle, accounts: &[Account]) {
    let text = serde_json::to_string_pretty(accounts).unwrap_or_default();
    let _ = fs::write(data_dir(app).join("accounts.json"), text);
}

fn label(id: &str) -> String {
    format!("acct-{id}")
}

fn main_window(app: &AppHandle) -> Window {
    app.get_window("main").expect("main window")
}

fn open_account(app: &AppHandle, a: &Account) -> Result<(), String> {
    let profile = uuid::Uuid::parse_str(&a.profile).map_err(|e| format!("{}: bad profile id: {e}", a.name))?;
    let script = BRIDGE
        .replace("__ACCOUNT__", &serde_json::to_string(&a.id).unwrap())
        .replace("__LOGIN__", &serde_json::to_string(&a.login).unwrap());
    let builder = WebviewBuilder::new(label(&a.id), WebviewUrl::External(HOME.parse().unwrap()))
        .initialization_script(&script)
        .profile_identifier(*profile.as_bytes());
    #[cfg(target_os = "macos")]
    let builder = builder.user_agent(USER_AGENT);
    let view = main_window(app)
        .add_child(builder, LogicalPosition::new(NARROW, 0.0), LogicalSize::new(400.0, 400.0))
        .map_err(|e| e.to_string())?;
    let _ = view.hide();
    Ok(())
}

/// Puts the sidebar on the left and the current account beside it; the other accounts are hidden.
fn layout(app: &AppHandle) {
    let s = app.state::<Shared>();
    let w = main_window(app);
    let scale = w.scale_factor().unwrap_or(1.0);
    let Ok(size) = w.inner_size() else { return };
    let size = size.to_logical::<f64>(scale);
    let side = if *s.wide.lock().unwrap() { WIDE } else { NARROW };
    if let Some(bar) = app.get_webview("sidebar") {
        let _ = bar.set_position(LogicalPosition::new(0.0, 0.0));
        let _ = bar.set_size(LogicalSize::new(side, size.height));
    }
    let current = s.current.lock().unwrap().clone();
    for a in s.accounts.lock().unwrap().iter() {
        let Some(view) = app.get_webview(&label(&a.id)) else { continue };
        if current.as_deref() == Some(a.id.as_str()) {
            let _ = view.set_position(LogicalPosition::new(side, 0.0));
            let _ = view.set_size(LogicalSize::new((size.width - side).max(100.0), size.height));
            let _ = view.show();
        } else {
            let _ = view.hide();
        }
    }
}

fn snapshot(app: &AppHandle) -> Value {
    let s = app.state::<Shared>();
    let accounts = s.accounts.lock().unwrap().clone();
    let current = s.current.lock().unwrap().clone();
    let status = s.status.lock().unwrap().clone();
    let wide = *s.wide.lock().unwrap();
    json!({ "accounts": accounts, "current": current, "status": status, "wide": wide })
}

fn select_account(app: &AppHandle, id: &str) {
    let s = app.state::<Shared>();
    if !s.accounts.lock().unwrap().iter().any(|a| a.id == id) {
        return;
    }
    *s.current.lock().unwrap() = Some(id.to_string());
    let _ = fs::write(data_dir(app).join("last-account"), id);
    layout(app);
    if let Some(view) = app.get_webview(&label(id)) {
        let _ = view.set_focus();
    }
    let _ = app.emit_to("sidebar", "changed", ());
}

fn go_home(app: &AppHandle, id: &str) {
    if let Some(view) = app.get_webview(&label(id)) {
        let _ = view.navigate(HOME.parse().unwrap());
    }
}

// ---- commands for the sidebar (local page only; see capabilities/) ----

#[tauri::command]
fn accounts(app: AppHandle) -> Value {
    snapshot(&app)
}

#[tauri::command]
async fn select(app: AppHandle, id: String) {
    select_account(&app, &id);
}

#[tauri::command]
async fn home(app: AppHandle, id: Option<String>) {
    if let Some(id) = id {
        go_home(&app, &id);
    }
}

#[tauri::command]
async fn widen(app: AppHandle, wide: bool) {
    *app.state::<Shared>().wide.lock().unwrap() = wide;
    layout(&app);
}

#[tauri::command]
async fn add(app: AppHandle, name: String, login: String, note: String, color: String) -> Result<(), String> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("A name is needed".into());
    }
    let s = app.state::<Shared>();
    let mut id: String = name.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    {
        let list = s.accounts.lock().unwrap();
        let base = id.clone();
        let mut n = 2;
        while list.iter().any(|a| a.id == id) {
            id = format!("{base}-{n}");
            n += 1;
        }
    }
    let account = Account { id: id.clone(), name, login, note, color, profile: uuid::Uuid::new_v4().to_string() };
    open_account(&app, &account)?;
    {
        let mut list = s.accounts.lock().unwrap();
        list.push(account);
        save_accounts(&app, &list);
    }
    *s.wide.lock().unwrap() = false;
    select_account(&app, &id);
    Ok(())
}

// ---- the one command Muse pages may call (capabilities/muse.json) ----

#[tauri::command]
fn report(app: AppHandle, account: String, kind: String, payload: Value) {
    let s = app.state::<Shared>();
    match kind.as_str() {
        "eval" => {
            let id = payload.get("id").and_then(Value::as_u64).unwrap_or(u64::MAX);
            if let Some(tx) = s.waiting.lock().unwrap().remove(&id) {
                let _ = tx.send(payload);
            }
        }
        "status" => {
            s.status.lock().unwrap().insert(account.clone(), payload.clone());
            let _ = app.emit_to("sidebar", "status", json!({ "account": account, "payload": payload }));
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

// ---- local control API: lets a developer tool (Claude, a script) read and drive the accounts ----

fn control_token(app: &AppHandle) -> String {
    let path = data_dir(app).join("control-token");
    if let Ok(t) = fs::read_to_string(&path) {
        if !t.trim().is_empty() {
            return t.trim().to_string();
        }
    }
    let token = uuid::Uuid::new_v4().simple().to_string();
    let _ = fs::write(&path, &token);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&path, fs::Permissions::from_mode(0o600));
    }
    token
}

/// Runs `src` (the body of an async function) in an account's page and waits for what it returns.
fn eval_in(app: &AppHandle, id: &str, src: &str) -> Value {
    let Some(view) = app.get_webview(&label(id)) else { return json!({ "error": "no such account" }) };
    let s = app.state::<Shared>();
    let n = s.next.fetch_add(1, Ordering::SeqCst);
    let (tx, rx) = mpsc::channel();
    s.waiting.lock().unwrap().insert(n, tx);
    let js = format!(
        "(async()=>{{let ok=true,v;try{{v=await (async()=>{{\n{src}\n}})()}}catch(e){{ok=false;v=String(e&&e.stack||e)}}window.__mm&&window.__mm.done({n},ok,v)}})()"
    );
    if let Err(e) = view.eval(js) {
        s.waiting.lock().unwrap().remove(&n);
        return json!({ "error": e.to_string() });
    }
    match rx.recv_timeout(Duration::from_secs(30)) {
        Ok(v) => v,
        Err(_) => {
            s.waiting.lock().unwrap().remove(&n);
            json!({ "error": "no answer in 30 s (the page is not on muse.ai, or the code hung)" })
        }
    }
}

fn control_api(app: AppHandle) {
    let settings = load_settings(&app);
    if !settings.control_api {
        return;
    }
    let token = format!("Bearer {}", control_token(&app));
    std::thread::spawn(move || {
        let server = match tiny_http::Server::http(("127.0.0.1", settings.control_port)) {
            Ok(s) => s,
            Err(e) => return eprintln!("MultiMuse control API is off: {e}"),
        };
        for mut req in server.incoming_requests() {
            let allowed = req.headers().iter().any(|h| h.field.equiv("Authorization") && h.value.as_str() == token);
            if !allowed {
                let _ = req.respond(tiny_http::Response::from_string("unauthorized").with_status_code(401));
                continue;
            }
            let mut body = String::new();
            let _ = req.as_reader().read_to_string(&mut body);
            let url = req.url().trim_matches('/').to_string();
            let parts: Vec<&str> = url.split('/').collect();
            let out = match (req.method().as_str(), parts.as_slice()) {
                ("GET", ["state"]) => snapshot(&app),
                ("POST", ["eval", id]) => eval_in(&app, id, &body),
                ("POST", ["select", id]) => {
                    select_account(&app, id);
                    json!({ "ok": true })
                }
                ("POST", ["home", id]) => {
                    go_home(&app, id);
                    json!({ "ok": true })
                }
                _ => json!({ "error": "unknown route; use GET /state, POST /eval/<id>, /select/<id>, /home/<id>" }),
            };
            let header = tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap();
            let _ = req.respond(tiny_http::Response::from_string(out.to_string()).with_header(header));
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Shared::default())
        .invoke_handler(tauri::generate_handler![accounts, select, home, widen, add, report])
        .setup(|app| {
            let handle = app.handle().clone();
            let window = WindowBuilder::new(app, "main")
                .title("MultiMuse")
                .inner_size(1240.0, 880.0)
                .min_inner_size(640.0, 420.0)
                .build()?;
            window.add_child(
                WebviewBuilder::new("sidebar", WebviewUrl::App("index.html".into())),
                LogicalPosition::new(0.0, 0.0),
                LogicalSize::new(NARROW, 880.0),
            )?;

            let list = load_accounts(&handle);
            let last = fs::read_to_string(data_dir(&handle).join("last-account")).ok();
            let current = last
                .filter(|id| list.iter().any(|a| &a.id == id))
                .or_else(|| list.first().map(|a| a.id.clone()));
            for a in &list {
                if let Err(e) = open_account(&handle, a) {
                    eprintln!("{e}");
                }
            }
            {
                let s = handle.state::<Shared>();
                *s.accounts.lock().unwrap() = list;
                *s.current.lock().unwrap() = current;
            }
            layout(&handle);

            let h = handle.clone();
            window.on_window_event(move |e| {
                if matches!(e, WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. }) {
                    layout(&h);
                }
            });
            control_api(handle);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("MultiMuse failed to start");
}
