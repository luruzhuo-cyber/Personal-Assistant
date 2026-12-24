use crate::storage::{
    capture::{Idea, Timer},
    database::Database,
};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
#[tauri::command]
pub fn list_timers(app: AppHandle) -> Result<Vec<Timer>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .timers()
}
#[tauri::command]
pub fn change_timer(app: AppHandle, id: String, running: bool) -> Result<Timer, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .timer_change(&id, running, chrono::Utc::now().timestamp())
}
#[tauri::command]
pub fn list_ideas(app: AppHandle, status: String) -> Result<Vec<Idea>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .list_ideas(&status)
}
#[tauri::command]
pub fn save_idea(
    app: AppHandle,
    id: Option<String>,
    content: String,
    url: Option<String>,
) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_idea(id.as_deref(), &content, url.as_deref())
}
#[tauri::command]
pub fn delete_idea(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .delete_idea(&id)
}
#[tauri::command]
pub fn set_idea_status(app: AppHandle, id: String, status: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .set_idea_status(&id, &status)
}
#[tauri::command]
pub fn convert_idea(
    app: AppHandle,
    id: String,
    target: String,
    day: String,
    overwrite: bool,
) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .convert_idea(&id, &target, &day, overwrite)
}

#[tauri::command]
pub fn list_idea_categories(
    app: AppHandle,
) -> Result<Vec<crate::storage::capture::IdeaCategory>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .list_idea_categories()
}
#[tauri::command]
pub fn create_idea_category(
    app: AppHandle,
    name: String,
) -> Result<crate::storage::capture::IdeaCategory, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .create_idea_category(&name)
}
#[tauri::command]
pub fn assign_idea_category(
    app: AppHandle,
    id: String,
    category_id: Option<String>,
) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .assign_idea_category(&id, category_id.as_deref())
}
#[tauri::command]
pub fn delete_idea_category(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .delete_idea_category(&id)
}
