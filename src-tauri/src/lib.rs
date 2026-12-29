//! MultiMuse: several Muse accounts in one window. Each account is Muse's web app (https://muse.ai) in its own
//! web view and browsing profile, so every account stays signed in on its own and keeps running in the background.
//! Our own page (the shell) fills the window under the accounts' pages: the account rail on the left, the bar
//! above each pane, the dividers between panes, and the full-window screens (welcome, add, edit, settings).

mod accounts;
mod control;
mod notify;
mod settings;

use std::fs;
use std::path::PathBuf;
use tauri::menu::{Menu, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
use tauri::webview::WebviewBuilder;
use tauri::window::{Window, WindowBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Theme, WebviewUrl, WindowEvent, Wry};

use accounts::Shared;

pub const RAIL: f64 = 76.0;
pub const BAR: f64 = 44.0;
pub const HOME: &str = "https://muse.ai/";
/// The label of our own page's web view.
pub const SHELL: &str = "shell";

pub fn data_dir(app: &AppHandle) -> PathBuf {
    let dir = app.path().app_config_dir().expect("no config folder");
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn main_window(app: &AppHandle) -> Window {
    app.get_window("main").expect("main window")
}

fn item(app: &AppHandle, id: &str, text: &str, keys: Option<&str>) -> tauri::Result<tauri::menu::MenuItem<Wry>> {
    let b = MenuItemBuilder::with_id(id, text);
    match keys {
        Some(k) => b.accelerator(k).build(app),
        None => b.build(app),
    }
}

fn build_menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let list = app.state::<Shared>().accounts.lock().unwrap().clone();
    let app_menu = SubmenuBuilder::new(app, "MultiMuse")
        .about(None)
        .separator()
        .item(&item(app, "settings", "Settings…", Some("CmdOrCtrl+,"))?)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .quit()
        .build()?;
    let edit = SubmenuBuilder::new(app, "Edit").undo().redo().separator().cut().copy().paste().select_all().build()?;
    let view = SubmenuBuilder::new(app, "View")
        .item(&item(app, "back", "Back", Some("CmdOrCtrl+["))?)
        .item(&item(app, "forward", "Forward", Some("CmdOrCtrl+]"))?)
        .item(&item(app, "reload", "Reload", Some("CmdOrCtrl+R"))?)
        .item(&item(app, "home", "Muse Home", Some("CmdOrCtrl+Shift+H"))?)
        .separator();
    let mode = app.state::<Shared>().panes.lock().unwrap().mode.clone();
    let mut view = view;
    for (i, (id, name)) in accounts::LAYOUTS.iter().enumerate() {
        let text = if *id == mode { format!("✓ {name}") } else { name.to_string() };
        view = view.item(&item(app, &format!("layout:{id}"), &text, Some(&format!("CmdOrCtrl+Alt+{}", i + 1)))?);
    }
    let view = view.separator().fullscreen().build()?;
    let mut acc = SubmenuBuilder::new(app, "Accounts")
        .item(&item(app, "add", "Add Account…", Some("CmdOrCtrl+N"))?)
        .item(&item(app, "edit", "Edit This Account…", Some("CmdOrCtrl+E"))?)
        .separator()
        .item(&item(app, "next", "Next Account", Some("Ctrl+Tab"))?)
        .item(&item(app, "prev", "Previous Account", Some("Ctrl+Shift+Tab"))?)
        .separator();
    for (i, a) in list.iter().enumerate() {
        let keys = (i < 9).then(|| format!("CmdOrCtrl+{}", i + 1));
        acc = acc.item(&item(app, &format!("acct:{i}"), &a.name, keys.as_deref())?);
    }
    let window = SubmenuBuilder::new(app, "Window").minimize().maximize().separator().close_window().build()?;
    MenuBuilder::new(app).items(&[&app_menu, &edit, &view, &acc.build()?, &window]).build()
}

pub fn refresh_menu(app: &AppHandle) {
    if let Ok(menu) = build_menu(app) {
        let _ = app.set_menu(menu);
    }
}

/// The height of the menu bar where it takes room from the window's inner size: on Linux. 0 elsewhere.
#[cfg(target_os = "linux")]
pub fn menu_height(app: &AppHandle) -> f64 {
    use gtk::prelude::*;
    use std::sync::atomic::{AtomicI32, Ordering::SeqCst};
    static HEIGHT: AtomicI32 = AtomicI32::new(0);
    let measure = |app: &AppHandle| {
        let Ok(rows) = main_window(app).default_vbox() else { return };
        HEIGHT.store(rows.children().iter().filter(|c| c.is::<gtk::MenuBar>()).map(|c| c.preferred_height().1).sum(), SeqCst);
    };
    // GTK may only be asked on the main thread; its answer stays the same afterwards.
    if gtk::is_initialized_main_thread() {
        measure(app);
    } else if HEIGHT.load(SeqCst) == 0 {
        let (tx, rx) = std::sync::mpsc::channel();
        let app2 = app.clone();
        let _ = app.run_on_main_thread(move || {
            measure(&app2);
            let _ = tx.send(());
        });
        let _ = rx.recv_timeout(std::time::Duration::from_secs(1));
    }
    HEIGHT.load(SeqCst).into()
}

#[cfg(not(target_os = "linux"))]
pub fn menu_height(_app: &AppHandle) -> f64 {
    0.0
}

fn on_menu(app: &AppHandle, id: &str) {
    match id {
        "settings" => accounts::show_screen(app, "settings"),
        "add" => accounts::show_screen(app, "add"),
        "edit" => {
            if let Some(cur) = accounts::current(app) {
                accounts::show_screen(app, &format!("edit:{cur}"));
            }
        }
        "next" => accounts::step_account(app, 1),
        "prev" => accounts::step_account(app, -1),
        "back" | "forward" | "reload" | "home" => accounts::navigate_current(app, id),
        _ if id.starts_with("layout:") => {
            accounts::set_layout(app, &id[7..]);
            refresh_menu(app);
        }
        _ => {
            if let Some(i) = id.strip_prefix("acct:").and_then(|n| n.parse::<usize>().ok()) {
                accounts::select_index(app, i);
            }
        }
    }
}

pub(crate) fn show_main(app: &AppHandle) {
    let w = main_window(app);
    let _ = w.unminimize();
    let _ = w.show();
    let _ = w.set_focus();
}

/// Moves the window so that all of it is on its screen, clear of the taskbar (small laptop screens).
fn keep_on_screen(window: &Window) {
    let (Ok(Some(screen)), Ok(at), Ok(size)) = (window.current_monitor(), window.outer_position(), window.outer_size()) else { return };
    let room = screen.work_area();
    let fit = |at: i32, len: u32, from: i32, all: u32| at.min(from + all as i32 - len as i32).max(from);
    let to = tauri::PhysicalPosition::new(
        fit(at.x, size.width, room.position.x, room.size.width),
        fit(at.y, size.height, room.position.y, room.size.height),
    );
    if to != at {
        let _ = window.set_position(to);
    }
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let s = app.state::<Shared>();
    *s.settings.lock().unwrap() = settings::load(app);

    let list = accounts::load(app);
    *s.overlay.lock().unwrap() = list.is_empty();
    *s.avatars.lock().unwrap() = accounts::load_avatars(app, &list);
    *s.panes.lock().unwrap() = accounts::load_panes(app);
    *s.accounts.lock().unwrap() = list.clone();

    // Always dark, like our own page: Muse's pages follow the window's theme. Never bigger than the screen.
    let builder = WindowBuilder::new(app, "main")
        .title("MultiMuse")
        .theme(Some(Theme::Dark))
        .inner_size(1280.0, 860.0)
        .min_inner_size(720.0, 480.0)
        .prevent_overflow();
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    let window = builder.build()?;
    keep_on_screen(&window);
    // The menu comes before the pages: on Linux it lies in the window above them, and pages that are already there
    // when it appears are drawn at the wrong height.
    refresh_menu(app);
    // Our page is added first, so the accounts' pages lie on top of it.
    let size = window.inner_size()?.to_logical::<f64>(window.scale_factor()?);
    window.add_child(WebviewBuilder::new(SHELL, WebviewUrl::App("index.html".into())), LogicalPosition::new(0.0, 0.0), LogicalSize::new(size.width, size.height))?;
    for a in &list {
        if let Err(e) = accounts::open_view(app, a) {
            eprintln!("{e}");
        }
    }
    s.focused.store(true, std::sync::atomic::Ordering::SeqCst);
    accounts::layout(app);

    let h = app.clone();
    window.on_window_event(move |e| match e {
        WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => accounts::layout(&h),
        WindowEvent::Focused(f) => accounts::window_focus(&h, *f),
        // On macOS closing the window keeps MultiMuse running (accounts stay signed in and notify);
        // the Dock icon brings it back.
        #[cfg(target_os = "macos")]
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            let _ = main_window(&h).hide();
        }
        _ => {}
    });
    notify::init(app);
    control::start(app.clone());
    heartbeat(app.clone());
    Ok(())
}

/// Shown in an account's pane when Muse can't be opened. It is also used in a data: address: no # and no %.
const NO_PAGE: &str = "<title>Muse</title><style>body{background:rgb(18,18,20);color:rgb(161,161,170);font:15px/1.6 system-ui,sans-serif;\
display:grid;place-content:center;height:100vh;margin:0;text-align:center}b{color:rgb(244,244,245);font-size:18px}</style>\
<body id=mm><div><b>Muse can't be reached</b><br>Check your internet connection. MultiMuse keeps trying.</div>";

/// What the heartbeat runs in each page: its checks; on an error page in Muse's place (Windows: chrome-error:, Linux:
/// about:blank with a text) our own message, and a new try every 15 seconds.
const BEAT: &str = r#"(() => {
  const ours = document.body?.id === "mm";
  const error = location.protocol === "chrome-error:" || (location.href === "about:blank" && document.body?.innerText.trim());
  if (!ours && !error) { window.__mm && window.__mm.tick(); return; }
  if (!ours) document.documentElement.innerHTML = PAGE;
  window.__mmTries = (window.__mmTries || 0) + 1;
  if (window.__mmTries % 5 === 0) location.href = "HOME";
})()"#;

/// Every 3 seconds each Muse page checks its state and new replies. Driven from here because a page's own timers
/// are throttled while the window is covered, and noticing replies then is the point.
fn heartbeat(app: AppHandle) {
    let beat = BEAT.replace("HOME", HOME).replace("PAGE", &serde_json::to_string(NO_PAGE).unwrap());
    let no_page: tauri::Url = format!("data:text/html;charset=utf-8,{NO_PAGE}").parse().unwrap();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let ids: Vec<String> = app.state::<Shared>().accounts.lock().unwrap().iter().map(|a| a.id.clone()).collect();
        for id in ids {
            if let Some(view) = app.get_webview(&accounts::label(&id)) {
                // No address at all: the very first load failed (macOS shows nothing then).
                if view.url().is_err() {
                    let _ = view.navigate(no_page.clone());
                }
                let _ = view.eval(&beat);
            }
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_main(app)))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_window_state::Builder::new().build())
        .manage(Shared::default())
        .invoke_handler(tauri::generate_handler![
            accounts::state,
            accounts::select,
            accounts::nav,
            accounts::overlay,
            accounts::layout_mode,
            accounts::pane,
            accounts::resize_panes,
            accounts::test_notification,
            accounts::add,
            accounts::update,
            accounts::remove,
            accounts::reorder,
            accounts::save_settings,
            accounts::open_link,
            accounts::report,
        ])
        .on_menu_event(|app, e| on_menu(app, e.id().as_ref()))
        .setup(|app| setup(app.handle()))
        .build(tauri::generate_context!())
        .expect("MultiMuse failed to start");
    app.run(|app, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = event {
            show_main(app);
        }
        let _ = (app, event);
    });
}
