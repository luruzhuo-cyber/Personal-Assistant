mod commands;
mod desktop;
mod domain;
mod platform;
mod reminders;
mod storage;
mod tools;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Mutex,
};
use tauri::Manager;
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_global_shortcut::GlobalShortcutExt;
#[derive(Clone, Serialize, Deserialize)]
struct Settings {
    shortcut: String,
    edge_enabled: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut: if cfg!(target_os = "macos") {
                "Command+Shift+Space"
            } else {
                "Control+Shift+Space"
            }
            .into(),
            edge_enabled: true,
        }
    }
}
struct AppState {
    edge_samples: AtomicU64,
    edge_total_us: AtomicU64,
    show_last_us: AtomicU64,
    show_count: AtomicU64,
    auto_hide: AtomicBool,
    editing: AtomicBool,
    goal_dragging: AtomicBool,
    tools_editing: AtomicBool,
    material: Mutex<String>,
    settings: Mutex<Settings>,
    pinned: AtomicBool,
    startup_error: Mutex<Option<String>>,
}
fn settings_path(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_config_dir()
        .map(|p| p.join("settings.json"))
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn get_settings(app: tauri::AppHandle) -> Result<Settings, String> {
    app.state::<AppState>()
        .settings
        .lock()
        .map(|s| s.clone())
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn startup_error(app: tauri::AppHandle) -> Option<String> {
    app.state::<AppState>()
        .startup_error
        .lock()
        .ok()
        .and_then(|e| e.clone())
}
#[tauri::command]
fn save_settings(app: tauri::AppHandle, settings: Settings) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut old = state.settings.lock().map_err(|e| e.to_string())?;
    let changed = old.shortcut != settings.shortcut;
    if changed {
        desktop::shortcuts::register(&app, &settings.shortcut)?;
    }
    let result = app
        .state::<Mutex<storage::database::Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_settings(&settings);
    if let Err(e) = result {
        if changed {
            let _ = app.global_shortcut().unregister(settings.shortcut.as_str());
        }
        return Err(e);
    }
    if changed {
        let _ = app.global_shortcut().unregister(old.shortcut.as_str());
    }
    *old = settings;
    Ok(())
}
#[tauri::command]
fn hide_panel(app: tauri::AppHandle) -> Result<(), String> {
    desktop::panel::hide_explicit(&app)
}
#[tauri::command]
fn set_pinned(app: tauri::AppHandle, pinned: bool) {
    app.state::<AppState>()
        .pinned
        .store(pinned, Ordering::Relaxed);
}
#[tauri::command]
fn autostart_status(app: tauri::AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}
#[tauri::command]
fn set_autostart(app: tauri::AppHandle, enabled: bool) -> Result<(), String> {
    if enabled {
        app.autolaunch().enable()
    } else {
        app.autolaunch().disable()
    }
    .map_err(|e| e.to_string())
}
#[tauri::command]
fn set_tools_editing(app: tauri::AppHandle, editing: bool) {
    app.state::<AppState>()
        .tools_editing
        .store(editing, Ordering::Relaxed);
}
#[tauri::command]
fn set_goal_dragging(app: tauri::AppHandle, dragging: bool) {
    app.state::<AppState>()
        .goal_dragging
        .store(dragging, Ordering::Relaxed);
}
#[tauri::command]
fn set_editing(app: tauri::AppHandle, editing: bool) {
    app.state::<AppState>()
        .editing
        .store(editing, Ordering::Relaxed);
}
#[derive(Serialize)]
struct DesktopStatus {
    material: String,
    editing: bool,
    pinned: bool,
    monitors: usize,
}
#[tauri::command]
fn desktop_status(app: tauri::AppHandle) -> Result<DesktopStatus, String> {
    let state = app.state::<AppState>();
    let material = state.material.lock().map_err(|e| e.to_string())?.clone();
    Ok(DesktopStatus {
        material,
        editing: state.editing.load(Ordering::Relaxed),
        pinned: state.pinned.load(Ordering::Relaxed),
        monitors: app.available_monitors().map_err(|e| e.to_string())?.len(),
    })
}
#[tauri::command]
fn performance_status(app: tauri::AppHandle) -> serde_json::Value {
    let state = app.state::<AppState>();
    let samples = state.edge_samples.load(Ordering::Relaxed);
    serde_json::json!({"edge_samples":samples,"edge_mean_us":if samples>0{state.edge_total_us.load(Ordering::Relaxed)/samples}else{0},"show_last_us":state.show_last_us.load(Ordering::Relaxed),"show_count":state.show_count.load(Ordering::Relaxed),"poll_interval_ms":100})
}
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            let _ = desktop::panel::show(app, true);
        }))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .manage(AppState {
            edge_samples: AtomicU64::new(0),
            edge_total_us: AtomicU64::new(0),
            show_last_us: AtomicU64::new(0),
            show_count: AtomicU64::new(0),
            auto_hide: AtomicBool::new(false),
            editing: AtomicBool::new(false),
            goal_dragging: AtomicBool::new(false),
            tools_editing: AtomicBool::new(false),
            material: Mutex::new("pending".into()),
            settings: Mutex::new(Settings::default()),
            pinned: AtomicBool::new(false),
            startup_error: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            commands::knowledge::list_knowledge,
            commands::knowledge::save_knowledge,
            commands::knowledge::delete_knowledge,
            commands::knowledge::get_reminder,
            commands::knowledge::set_reminder,
            commands::knowledge::snooze_reminder,
            commands::knowledge::test_notification,
            commands::planning::list_goals,
            commands::planning::save_goal,
            commands::planning::delete_goal,
            commands::planning::list_tasks,
            commands::planning::save_task,
            commands::planning::delete_task,
            commands::planning::move_task,
            commands::planning::move_goal_node,
            commands::daily::get_daily_review,
            commands::daily::save_daily_review,
            commands::daily::list_time_entries,
            commands::daily::save_time_entry,
            commands::daily::delete_time_entry,
            commands::daily::list_activity_categories,
            commands::capture::list_timers,
            commands::capture::change_timer,
            commands::capture::list_ideas,
            commands::capture::list_idea_categories,
            commands::capture::create_idea_category,
            commands::capture::assign_idea_category,
            commands::capture::delete_idea_category,
            commands::capture::save_idea,
            commands::capture::delete_idea,
            commands::capture::set_idea_status,
            commands::capture::convert_idea,
            get_settings,
            save_settings,
            startup_error,
            hide_panel,
            set_pinned,
            set_editing,
            set_goal_dragging,
            set_tools_editing,
            desktop_status,
            performance_status,
            autostart_status,
            set_autostart,
            commands::data::get_draft,
            commands::data::save_draft,
            commands::data::data_status,
            commands::data::list_backups,
            commands::data::create_backup,
            commands::tools::vault_list,
            commands::tools::vault_get,
            commands::tools::vault_save,
            commands::tools::vault_trash,
            commands::tools::vault_copy,
            commands::tools::vault_backup,
            commands::tools::vault_backups,
            commands::tools::vault_restore,
            commands::tools::pomodoro_state,
            commands::tools::pomodoro_action,
            commands::data::export_data,
            commands::data::get_appearance,
            commands::data::save_appearance,
            commands::data::backup_records,
            commands::data::restore_record,
            commands::data::restore_backup
        ])
        .setup(|app| {
            let handle = app.handle();
            let data_dir = app.path().app_data_dir()?;
            app.manage(Mutex::new(tools::vault::Vault::new(
                data_dir.join("vault.bin"),
            )));
            let mut database = storage::database::Database::open(&data_dir.join("partner.sqlite3"))
                .map_err(std::io::Error::other)?;
            let legacy = settings_path(handle).ok();
            let loaded = database
                .load_or_import_settings(legacy.as_deref())
                .map_err(std::io::Error::other)?;
            *app.state::<AppState>().settings.lock().unwrap() = loaded;
            app.manage(Mutex::new(database));
            let shortcut = app
                .state::<AppState>()
                .settings
                .lock()
                .unwrap()
                .shortcut
                .clone();
            if let Err(e) = desktop::shortcuts::register(handle, &shortcut) {
                *app.state::<AppState>().startup_error.lock().unwrap() = Some(e);
            }
            desktop::tray::setup(app)?;
            let w = app.get_webview_window("panel").unwrap();
            let material = platform::apply_material(&w);
            *app.state::<AppState>().material.lock().unwrap() = material;
            let h = handle.clone();
            w.on_window_event(move |event| {
                if matches!(event, tauri::WindowEvent::Focused(false)) {
                    let app = h.clone();
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(300));
                        let handle = app.clone();
                        let _ = app.run_on_main_thread(move || {
                            let state = handle.state::<AppState>();
                            if !state.pinned.load(Ordering::Relaxed)
                                && !state.editing.load(Ordering::Relaxed)
                                && !state.goal_dragging.load(Ordering::Relaxed)
                                && !state.tools_editing.load(Ordering::Relaxed)
                            {
                                if let Some(window) = handle.get_webview_window("panel") {
                                    if window.is_focused().ok() == Some(false) {
                                        let _ = desktop::panel::hide(&handle);
                                    }
                                }
                            }
                        });
                    });
                }
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = desktop::panel::hide_explicit(&h);
                }
            });
            desktop::edge_trigger::start(handle.clone());
            reminders::start(handle.clone());
            let pomodoro_app = handle.clone();
            std::thread::spawn(move || {
                use tauri_plugin_notification::NotificationExt;
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    let result = pomodoro_app
                        .state::<Mutex<storage::database::Database>>()
                        .lock()
                        .map_err(|e| e.to_string())
                        .map(|mut db| db.pomodoro_tick(chrono::Utc::now().timestamp()));
                    if let Ok(Ok(Some(message))) = result {
                        let _ = pomodoro_app
                            .notification()
                            .builder()
                            .title("Partner 番茄钟")
                            .body(message)
                            .show();
                    }
                }
            });
            if !std::env::args().any(|a| a == "--autostart") {
                desktop::panel::show(handle, true).map_err(std::io::Error::other)?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Partner startup failed");
}
