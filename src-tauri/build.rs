fn main() {
    // Listing the commands turns each into a permission (allow-<name>), so capabilities/ can give
    // Muse's pages only `report` and keep the rest for our own sidebar.
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(
        tauri_build::AppManifest::new().commands(&[
            "state", "select", "nav", "overlay", "layout_mode", "pane", "resize_panes", "test_notification", "add", "update", "remove", "reorder", "save_settings", "open_link",
            "report",
        ]),
    ))
    .expect("tauri build failed");
}
