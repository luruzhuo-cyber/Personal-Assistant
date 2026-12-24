use crate::storage::{
    daily::{Category, Entry, EntryInput, Review},
    database::Database,
};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
#[tauri::command]
pub fn get_daily_review(app: AppHandle, day: String) -> Result<Review, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .daily_review(&day)
}
#[tauri::command]
pub fn save_daily_review(app: AppHandle, input: Review) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_daily_review(input)
}
#[tauri::command]
pub fn list_time_entries(app: AppHandle, day: String) -> Result<Vec<Entry>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .time_entries(&day)
}
#[tauri::command]
pub fn save_time_entry(app: AppHandle, input: EntryInput) -> Result<Vec<String>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_time_entry(input)
}
#[tauri::command]
pub fn delete_time_entry(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .delete_time_entry(&id)
}
#[tauri::command]
pub fn list_activity_categories(app: AppHandle) -> Result<Vec<Category>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .activity_categories()
}
