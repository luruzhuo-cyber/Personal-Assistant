use crate::{
    storage::database::{BackupFile, Database, Draft},
    AppState,
};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
fn folder(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path()
        .app_data_dir()
        .map(|p| p.join("backups"))
        .map_err(|e| e.to_string())
}
#[derive(Serialize)]
pub struct DataStatus {
    database_path: String,
    backup_directory: String,
    schema_version: i64,
}
#[tauri::command]
pub fn data_status(app: AppHandle) -> Result<DataStatus, String> {
    Ok(DataStatus {
        database_path: app
            .path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("partner.sqlite3")
            .display()
            .to_string(),
        backup_directory: folder(&app)?.display().to_string(),
        schema_version: app
            .state::<Mutex<Database>>()
            .lock()
            .map_err(|e| e.to_string())?
            .version()?,
    })
}
#[tauri::command]
pub fn get_draft(app: AppHandle, module: String) -> Result<Option<Draft>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .get_draft(&module)
}
#[tauri::command]
pub fn save_draft(
    app: AppHandle,
    module: String,
    title: String,
    content: String,
) -> Result<Draft, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_draft(&module, &title, &content)
}
#[tauri::command]
pub fn list_backups(app: AppHandle) -> Result<Vec<BackupFile>, String> {
    Database::list_backups(&folder(&app)?)
}
#[tauri::command]
pub fn create_backup(app: AppHandle) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .backup(&folder(&app)?)
}
#[tauri::command]
pub fn restore_backup(app: AppHandle, name: String) -> Result<String, String> {
    let state = app.state::<AppState>();
    let mut current = state.settings.lock().map_err(|e| e.to_string())?;
    let directory = folder(&app)?;
    let incoming = Database::backup_settings(&directory, &name)?;
    let changed = current.shortcut != incoming.shortcut;
    if changed {
        crate::desktop::shortcuts::register(&app, &incoming.shortcut)?;
    }
    let result = app
        .state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .restore(&directory, &name);
    match result {
        Ok(safety) => {
            if changed {
                let _ = app.global_shortcut().unregister(current.shortcut.as_str());
            }
            *current = incoming;
            Ok(safety)
        }
        Err(e) => {
            if changed {
                let _ = app.global_shortcut().unregister(incoming.shortcut.as_str());
            }
            Err(e)
        }
    }
}

#[tauri::command]
pub fn backup_records(
    app: AppHandle,
    name: String,
    table: String,
) -> Result<Vec<crate::storage::database::BackupRecord>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .backup_records(&folder(&app)?, &name, &table)
}
#[tauri::command]
pub fn restore_record(
    app: AppHandle,
    name: String,
    table: String,
    id: String,
    mode: String,
) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .restore_record(&folder(&app)?, &name, &table, &id, &mode)
}

#[tauri::command]
pub fn export_data(app: AppHandle, format: String) -> Result<String, String> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("exports");
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .export_data(&directory, &format)
}

#[tauri::command]
pub fn get_appearance(app: AppHandle) -> Result<Option<serde_json::Value>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .appearance()
}
#[tauri::command]
pub fn save_appearance(app: AppHandle, value: serde_json::Value) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_appearance(value)
}
