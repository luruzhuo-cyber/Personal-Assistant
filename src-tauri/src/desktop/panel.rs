use crate::AppState;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize};
pub fn show(app: &AppHandle, focus: bool) -> Result<(), String> {
    let show_started = std::time::Instant::now();
    let w = app.get_webview_window("panel").ok_or("Panel missing")?;
    let cursor = app.cursor_position().map_err(|e| e.to_string())?;
    let monitor = app
        .monitor_from_point(cursor.x, cursor.y)
        .map_err(|e| e.to_string())?
        .or(app.primary_monitor().map_err(|e| e.to_string())?);
    if let Some(m) = monitor {
        let area = m.work_area();
        let scale = m.scale_factor();
        let width = (400.0 * scale).round() as u32;
        w.set_size(PhysicalSize::new(
            width.min(area.size.width),
            area.size.height,
        ))
        .map_err(|e| e.to_string())?;
        w.set_position(PhysicalPosition::new(
            area.position.x + area.size.width as i32 - width.min(area.size.width) as i32,
            area.position.y,
        ))
        .map_err(|e| e.to_string())?;
    }
    w.set_always_on_top(true).map_err(|e| e.to_string())?;
    w.show().map_err(|e| e.to_string())?;
    app.state::<AppState>()
        .auto_hide
        .store(!focus, std::sync::atomic::Ordering::Relaxed);
    if focus {
        w.set_focus().map_err(|e| e.to_string())?;
    }
    app.state::<AppState>().show_last_us.store(
        show_started.elapsed().as_micros() as u64,
        std::sync::atomic::Ordering::Relaxed,
    );
    app.state::<AppState>()
        .show_count
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}
pub fn hide_explicit(app: &AppHandle) -> Result<(), String> {
    app.get_webview_window("panel")
        .ok_or("Panel missing")?
        .hide()
        .map_err(|e| e.to_string())
}
pub fn hide(app: &AppHandle) -> Result<(), String> {
    if app
        .state::<AppState>()
        .pinned
        .load(std::sync::atomic::Ordering::Relaxed)
    {
        return Ok(());
    }
    app.get_webview_window("panel")
        .ok_or("Panel missing")?
        .hide()
        .map_err(|e| e.to_string())
}
pub fn toggle(app: &AppHandle) -> Result<(), String> {
    let w = app.get_webview_window("panel").ok_or("Panel missing")?;
    if w.is_visible().map_err(|e| e.to_string())? {
        hide(app)
    } else {
        show(app, true)
    }
}
