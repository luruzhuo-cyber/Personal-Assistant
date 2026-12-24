use crate::tools::vault::{Account, AccountSummary, Vault};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};
#[tauri::command]
pub fn vault_list(app: AppHandle) -> Result<Vec<AccountSummary>, String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .list()
}
#[tauri::command]
pub fn vault_get(app: AppHandle, id: String) -> Result<Account, String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .get(&id)
}
#[tauri::command]
pub fn vault_save(app: AppHandle, account: Account) -> Result<String, String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .save(account)
}
#[tauri::command]
pub fn vault_trash(app: AppHandle, id: String, deleted: bool) -> Result<(), String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .trash(&id, deleted)
}
#[tauri::command]
pub fn vault_backup(app: AppHandle) -> Result<String, String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .backup()
}
#[tauri::command]
pub fn vault_backups(app: AppHandle) -> Result<Vec<String>, String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .backups()
}
#[tauri::command]
pub fn vault_restore(app: AppHandle, name: String) -> Result<String, String> {
    app.state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .restore(&name)
}
#[tauri::command]
pub fn vault_copy(app: AppHandle, id: String, field: String) -> Result<(), String> {
    let account = app
        .state::<Mutex<Vault>>()
        .lock()
        .map_err(|e| e.to_string())?
        .get(&id)?;
    let text = match field.as_str() {
        "username" => account.username,
        "password" => account.password,
        _ => return Err("请选择账号或密码".into()),
    };
    #[cfg(windows)]
    let owner = app
        .get_webview_window("panel")
        .ok_or("窗口不可用")?
        .hwnd()
        .map_err(|e| e.to_string())?
        .0 as usize;
    #[cfg(not(windows))]
    let owner = 0;
    crate::tools::clipboard::copy(owner, &text, field == "password")
}

#[tauri::command]
pub fn pomodoro_state(app: AppHandle) -> Result<crate::storage::pomodoro::Pomodoro, String> {
    app.state::<Mutex<crate::storage::database::Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .pomodoro_state(chrono::Utc::now().timestamp())
}
#[tauri::command]
pub fn pomodoro_action(
    app: AppHandle,
    operation: String,
    input: Option<crate::storage::pomodoro::Pomodoro>,
) -> Result<crate::storage::pomodoro::Pomodoro, String> {
    app.state::<Mutex<crate::storage::database::Database>>()
        .lock()
        .map_err(|e| e.to_string())?
        .pomodoro_action(&operation, input, chrono::Utc::now().timestamp())
}
