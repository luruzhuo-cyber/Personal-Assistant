use tauri::Emitter;
pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let show = tauri::menu::MenuItem::with_id(app, "show", "显示 Partner", true, None::<&str>)?;
    let settings = tauri::menu::MenuItem::with_id(app, "settings", "交互设置", true, None::<&str>)?;
    let quit = tauri::menu::MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = tauri::menu::Menu::with_items(app, &[&show, &settings, &quit])?;
    tauri::tray::TrayIconBuilder::new()
        .icon(tauri::image::Image::from_bytes(include_bytes!(
            "../../icons/icon.png"
        ))?)
        .tooltip("Partner · 随时在侧")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => {
                let _ = crate::desktop::panel::show(app, true);
            }
            "settings" => {
                let _ = crate::desktop::panel::show(app, true);
                let _ = app.emit("open-settings", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click {
                button: tauri::tray::MouseButton::Left,
                button_state: tauri::tray::MouseButtonState::Up,
                ..
            } = event
            {
                let _ = crate::desktop::panel::toggle(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
