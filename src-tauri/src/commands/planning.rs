use crate::storage::{
    database::Database,
    planning::{Goal, GoalInput, Task, TaskInput},
};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
#[tauri::command]
pub fn list_goals(app: AppHandle) -> Result<Vec<Goal>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .list_goals()
}
#[tauri::command]
pub fn save_goal(app: AppHandle, input: GoalInput) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_goal(input)
}
#[tauri::command]
pub fn delete_goal(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .delete_goal(&id)
}
#[tauri::command]
pub fn list_tasks(app: AppHandle, day: String) -> Result<Vec<Task>, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .list_tasks(&day)
}
#[tauri::command]
pub fn save_task(app: AppHandle, input: TaskInput) -> Result<String, String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save_task(input)
}
#[tauri::command]
pub fn delete_task(app: AppHandle, id: String) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .delete_task(&id)
}
#[tauri::command]
pub fn move_task(app: AppHandle, id: String, direction: i32) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .move_task(&id, direction)
}

#[tauri::command]
pub fn move_goal_node(
    app: AppHandle,
    id: String,
    parent: Option<String>,
    before: Option<String>,
) -> Result<(), String> {
    app.state::<Mutex<Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .move_goal_node(&id, parent.as_deref(), before.as_deref())
}
