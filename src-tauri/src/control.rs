//! Local control API: lets a script or developer tool read and drive the accounts.
//! 127.0.0.1 only, every request with `Authorization: Bearer <token>` (the token file is readable only by you).
//! Off in the public app unless turned on in Settings; on in MultiMuse Dev.

use serde_json::{json, Value};
use std::fs;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::time::Duration;
use tauri::{AppHandle, Manager};

use crate::accounts::{label, navigate, select_account, set_layout, show_screen, snapshot, Shared};
use crate::data_dir;

pub fn token(app: &AppHandle) -> String {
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

pub fn start(app: AppHandle) {
    let settings = app.state::<Shared>().settings.lock().unwrap().clone();
    if !settings.control_api {
        return;
    }
    let expected = format!("Bearer {}", token(&app));
    std::thread::spawn(move || {
        let server = match tiny_http::Server::http(("127.0.0.1", settings.control_port)) {
            Ok(s) => s,
            Err(e) => return eprintln!("MultiMuse control API is off: {e}"),
        };
        for mut req in server.incoming_requests() {
            let allowed = req.headers().iter().any(|h| h.field.equiv("Authorization") && h.value.as_str() == expected);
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
                ("POST", ["screen", name]) => {
                    show_screen(&app, name);
                    json!({ "ok": true })
                }
                ("POST", ["layout", mode]) => {
                    set_layout(&app, mode);
                    crate::refresh_menu(&app);
                    json!({ "ok": true })
                }
                ("POST", ["notify-test"]) => match crate::notify::show(&app, None, "MultiMuse", "A test notification from the control API.") {
                    Ok(()) => json!({ "ok": true }),
                    Err(e) => json!({ "ok": false, "error": e }),
                },
                ("POST", ["home", id]) => {
                    navigate(&app, id, "home");
                    json!({ "ok": true })
                }
                _ => json!({ "error": "unknown route; use GET /state, POST /eval/<id>, /select/<id>, /home/<id>, /layout/<single|columns|grid>, /screen/<add|settings|edit:id>, /notify-test" }),
            };
            let header = tiny_http::Header::from_bytes("Content-Type", "application/json").unwrap();
            let _ = req.respond(tiny_http::Response::from_string(out.to_string()).with_header(header));
        }
    });
}
