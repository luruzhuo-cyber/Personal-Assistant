pub fn apply(window: &tauri::WebviewWindow) -> String {
    match window.set_effects(
        tauri::window::EffectsBuilder::new()
            .effect(tauri::window::Effect::Acrylic)
            .build(),
    ) {
        Ok(()) => "Windows Acrylic".into(),
        Err(e) => {
            eprintln!("Acrylic: {e}");
            format!("实色背景（材质诊断：{e}）")
        }
    }
}
