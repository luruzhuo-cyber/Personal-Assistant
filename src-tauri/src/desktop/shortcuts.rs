use tauri::AppHandle;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
pub fn register(app: &AppHandle, value: &str) -> Result<(), String> {
    let key: Shortcut = value.parse().map_err(|e| format!("快捷键格式错误：{e}"))?;
    app.global_shortcut()
        .on_shortcut(key, |app, _, event| {
            if event.state == ShortcutState::Pressed {
                if let Err(e) = super::panel::toggle(app) {
                    eprintln!("{e}")
                }
            }
        })
        .map_err(|e| format!("快捷键注册失败，请更换组合：{e}"))
}
