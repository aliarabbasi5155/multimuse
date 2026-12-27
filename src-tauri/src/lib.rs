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
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, WebviewUrl, WindowEvent, Wry};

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

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let s = app.state::<Shared>();
    *s.settings.lock().unwrap() = settings::load(app);

    let builder = WindowBuilder::new(app, "main").title("MultiMuse").inner_size(1280.0, 860.0).min_inner_size(720.0, 480.0);
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    let window = builder.build()?;
    // Added first, so the accounts' pages lie on top of it.
    let size = window.inner_size()?.to_logical::<f64>(window.scale_factor()?);
    window.add_child(WebviewBuilder::new(SHELL, WebviewUrl::App("index.html".into())), LogicalPosition::new(0.0, 0.0), LogicalSize::new(size.width, size.height))?;

    let list = accounts::load(app);
    for a in &list {
        if let Err(e) = accounts::open_view(app, a) {
            eprintln!("{e}");
        }
    }
    *s.overlay.lock().unwrap() = list.is_empty();
    *s.avatars.lock().unwrap() = accounts::load_avatars(app, &list);
    *s.panes.lock().unwrap() = accounts::load_panes(app);
    *s.accounts.lock().unwrap() = list;
    s.focused.store(true, std::sync::atomic::Ordering::SeqCst);
    accounts::layout(app);
    refresh_menu(app);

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

/// Every 3 seconds each Muse page checks its state and new replies. Driven from here because a page's own timers
/// are throttled while the window is covered, and noticing replies then is the point.
fn heartbeat(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(3));
        let ids: Vec<String> = app.state::<Shared>().accounts.lock().unwrap().iter().map(|a| a.id.clone()).collect();
        for id in ids {
            if let Some(view) = app.get_webview(&accounts::label(&id)) {
                let _ = view.eval("window.__mm && window.__mm.tick()");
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
