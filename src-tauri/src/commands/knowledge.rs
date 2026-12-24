use crate::storage::{
    database::Database,
    knowledge::{Knowledge, Reminder},
};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;
#[tauri::command]
pub fn list_knowledge(app: AppHandle, date: Option<String>) -> Result<Vec<Knowledge>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .list_knowledge(date.as_deref())
}
#[tauri::command]
pub fn save_knowledge(
    app: AppHandle,
    id: Option<String>,
    title: String,
    content: String,
    date: String,
) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_knowledge(id.as_deref(), &title, &content, &date)
}
#[tauri::command]
pub fn delete_knowledge(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .delete_knowledge(&id)
}
#[tauri::command]
pub fn get_reminder(app: AppHandle) -> Result<Reminder, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .get_reminder()
}
#[tauri::command]
pub fn set_reminder(app: AppHandle, enabled: bool, time: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .set_reminder(enabled, &time)
}
#[tauri::command]
pub fn snooze_reminder(app: AppHandle) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .snooze_reminder()
}
#[tauri::command]
pub fn test_notification(app: AppHandle) -> Result<(), String> {
    app.notification()
        .builder()
        .title("Partner · 知识内化")
        .body("留几分钟，用自己的话写下今天真正掌握的知识。")
        .show()
        .map_err(|e| e.to_string())
}
