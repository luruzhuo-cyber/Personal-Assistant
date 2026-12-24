#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
pub fn apply_material(window: &tauri::WebviewWindow) -> String {
    #[cfg(target_os = "windows")]
    {
        windows::apply(window)
    }
    #[cfg(target_os = "macos")]
    {
        macos::apply(window)
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let _ = window;
        "实色背景".into()
    }
}
