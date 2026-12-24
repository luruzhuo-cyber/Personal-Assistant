use crate::storage::database::Database;
use std::{sync::Mutex, time::Duration};
use tauri::{AppHandle, Emitter, Manager};
pub fn start(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        let now = chrono::Local::now().fixed_offset();
        let due = app
            .state::<Mutex<Database>>()
            .lock()
            .map_err(|e| e.to_string())
            .and_then(|mut db| db.claim_reminder(&now));
        match due {
            Ok(true) => {
                let result = crate::commands::knowledge::test_notification(app.clone());
                let _ = app.emit("knowledge-reminder", ());
                if let Ok(db) = app.state::<Mutex<Database>>().lock() {
                    let _ = db.finish_delivery(
                        &now.format("%Y-%m-%d").to_string(),
                        result.as_ref().err().map(String::as_str),
                    );
                }
            }
            Err(e) => eprintln!("Reminder scheduler: {e}"),
            _ => {}
        }
    });
}
