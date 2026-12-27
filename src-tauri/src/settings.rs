//! The app's settings, kept in settings.json in the app's config folder.

use serde::{Deserialize, Serialize};
use std::fs;
use tauri::AppHandle;

use crate::data_dir;

/// Control API ports: the dev build ("MultiMuse Dev", identifier ending in `.dev`) and the public app.
pub const DEV_CONTROL_PORT: u16 = 8160;
pub const APP_CONTROL_PORT: u16 = 8162;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// A system notification when a Muse replies in an account you are not looking at.
    pub notifications: bool,
    /// Put the first words of the reply in the notification (off: just "New reply").
    pub notification_preview: bool,
    /// The local control API for scripts and tools (127.0.0.1 only, token required).
    pub control_api: bool,
    pub control_port: u16,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { notifications: true, notification_preview: true, control_api: false, control_port: APP_CONTROL_PORT }
    }
}

pub fn is_dev_build(app: &AppHandle) -> bool {
    app.config().identifier.ends_with(".dev")
}

pub fn load(app: &AppHandle) -> Settings {
    let path = data_dir(app).join("settings.json");
    if let Some(s) = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()) {
        return s;
    }
    let mut s = Settings::default();
    if is_dev_build(app) {
        s.control_api = true;
        s.control_port = DEV_CONTROL_PORT;
    }
    save(app, &s);
    s
}

pub fn save(app: &AppHandle, s: &Settings) {
    let _ = fs::write(data_dir(app).join("settings.json"), serde_json::to_string_pretty(s).unwrap_or_default());
}
