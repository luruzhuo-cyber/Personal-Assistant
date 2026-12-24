pub fn apply(window: &tauri::WebviewWindow) -> String {
    match window.set_effects(
        tauri::window::EffectsBuilder::new()
            .effect(tauri::window::Effect::Sidebar)
            .build(),
    ) {
        Ok(()) => "macOS Sidebar".into(),
        Err(e) => {
            eprintln!("Sidebar material: {e}");
            format!("实色背景（材质诊断：{e}）")
        }
    }
}
