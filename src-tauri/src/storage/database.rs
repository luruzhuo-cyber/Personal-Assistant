use crate::Settings;
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
type Result<T> = std::result::Result<T, String>;
const APP_ID: i64 = 1347572818;
pub use crate::domain::Draft;
#[derive(Serialize)]
pub struct BackupFile {
    pub name: String,
    pub bytes: u64,
}
pub struct Database {
    pub(super) connection: Connection,
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn module_key(module: &str) -> Result<()> {
    if ["goals", "tasks", "ideas", "knowledge"].contains(&module) {
        Ok(())
    } else {
        Err("请选择有效的工作模块".into())
    }
}
impl Database {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(error)?;
        }
        let mut connection = Connection::open(path).map_err(error)?;
        connection
            .busy_timeout(Duration::from_secs(5))
            .map_err(error)?;
        connection
            .execute_batch("PRAGMA foreign_keys=ON;")
            .map_err(error)?;
        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(error)?;
        if version > 4 {
            return Err("数据库版本较新，请使用更新版本的 Partner 打开".into());
        }
        if version == 0 {
            let tx = connection.transaction().map_err(error)?;
            tx.execute_batch(include_str!("../../migrations/001_initial.sql"))
                .map_err(error)?;
            tx.commit().map_err(error)?;
        }
        Self::migrate(&mut connection)?;
        Self::validate(&connection)?;
        connection
            .execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL;")
            .map_err(error)?;
        Ok(Self { connection })
    }
    fn migrate(c: &mut Connection) -> Result<()> {
        let version: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(error)?;
        if version == 1 {
            Self::validate(c)?;
            let tx = c.transaction().map_err(error)?;
            tx.execute_batch(include_str!("../../migrations/002_daily_records.sql"))
                .map_err(error)?;
            tx.commit().map_err(error)?;
        }
        if version <= 2 {
            Self::validate(c)?;
            let tx = c.transaction().map_err(error)?;
            tx.execute_batch(include_str!("../../migrations/003_time_entry_goals.sql"))
                .map_err(error)?;
            tx.commit().map_err(error)?;
        }
        if version <= 3 {
            let tx = c.transaction().map_err(error)?;
            tx.execute_batch("ALTER TABLE goals ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0; CREATE INDEX goal_sort ON goals(parent_id,sort_order); INSERT INTO schema_migrations(version) VALUES(4); PRAGMA user_version=4;").map_err(error)?;
            tx.commit().map_err(error)?;
        }
        Ok(())
    }
    pub fn version(&self) -> Result<i64> {
        self.connection
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(error)
    }
    fn validate(c: &Connection) -> Result<()> {
        let integrity: String = c
            .query_row("PRAGMA quick_check", [], |r| r.get(0))
            .map_err(error)?;
        let id: i64 = c
            .query_row("PRAGMA application_id", [], |r| r.get(0))
            .map_err(error)?;
        let version: i64 = c
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(error)?;
        if integrity != "ok" || id != APP_ID || !(1..=4).contains(&version) {
            return Err("请选择完整且版本兼容的 Partner 数据库备份".into());
        }
        let foreign_key_error: Option<i64> = c
            .query_row("SELECT 1 FROM pragma_foreign_key_check LIMIT 1", [], |r| {
                r.get(0)
            })
            .optional()
            .map_err(error)?;
        if foreign_key_error.is_some() {
            return Err("备份中的关联数据校验失败".into());
        }
        for table in [
            "schema_migrations",
            "settings",
            "drafts",
            "goals",
            "key_results",
            "tasks",
            "ideas",
            "knowledge_entries",
            "reminders",
            "reminder_deliveries",
        ] {
            c.prepare(&format!("SELECT * FROM {table} LIMIT 0"))
                .map_err(error)?;
        }
        if version >= 2 {
            c.prepare("SELECT id,review_date,score,summary FROM daily_reviews LIMIT 0")
                .map_err(error)?;
            c.prepare("SELECT id,record_date,starts_at,ends_at,content,task_id,category_id,source,session_key FROM time_entries LIMIT 0").map_err(error)?;
            c.prepare("SELECT id,name,color FROM activity_categories LIMIT 0")
                .map_err(error)?;
        }
        if version >= 3 {
            c.prepare("SELECT goal_id FROM time_entries LIMIT 0")
                .map_err(error)?;
        }
        // Check the columns that are consumed immediately after restore.
        c.prepare("SELECT module,title,content,updated_at FROM drafts LIMIT 0")
            .map_err(error)?;
        c.prepare("SELECT key,value_json FROM settings LIMIT 0")
            .map_err(error)?;
        Ok(())
    }
    pub fn save_settings(&mut self, settings: &Settings) -> Result<()> {
        let value = serde_json::to_string(settings).map_err(error)?;
        self.connection.execute("INSERT INTO settings(key,value_json) VALUES('desktop',?1) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json",[value]).map_err(error)?;
        Ok(())
    }
    pub fn load_or_import_settings(&mut self, legacy: Option<&Path>) -> Result<Settings> {
        let value: Option<String> = self
            .connection
            .query_row(
                "SELECT value_json FROM settings WHERE key='desktop'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(error)?;
        if let Some(value) = value {
            return serde_json::from_str(&value).map_err(error);
        }
        let settings = if let Some(path) = legacy.filter(|p| p.exists()) {
            serde_json::from_slice(&std::fs::read(path).map_err(error)?)
                .map_err(|e| format!("旧设置读取失败，原文件已保留：{e}"))?
        } else {
            Settings::default()
        };
        self.save_settings(&settings)?;
        Ok(settings)
    }
    pub fn save_draft(&mut self, module: &str, title: &str, content: &str) -> Result<Draft> {
        module_key(module)?;
        if title.chars().count() > 200 || content.chars().count() > 100000 {
            return Err("标题最多 200 字，正文最多 100000 字；请缩短后重试".into());
        }
        let tx = self.connection.transaction().map_err(error)?;
        tx.execute("INSERT INTO drafts(module,title,content) VALUES(?1,?2,?3) ON CONFLICT(module) DO UPDATE SET title=excluded.title,content=excluded.content,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now')",params![module,title,content]).map_err(error)?;
        tx.commit().map_err(error)?;
        self.get_draft(module)?.ok_or("草稿保存后读取失败".into())
    }
    pub fn get_draft(&self, module: &str) -> Result<Option<Draft>> {
        module_key(module)?;
        self.connection
            .query_row(
                "SELECT module,title,content,updated_at FROM drafts WHERE module=?1",
                [module],
                |r| {
                    Ok(Draft {
                        module: r.get(0)?,
                        title: r.get(1)?,
                        content: r.get(2)?,
                        updated_at: r.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(error)
    }
    pub fn list_backups(folder: &Path) -> Result<Vec<BackupFile>> {
        std::fs::create_dir_all(folder).map_err(error)?;
        let mut files = Vec::new();
        for item in std::fs::read_dir(folder).map_err(error)? {
            let item = item.map_err(error)?;
            let name = item.file_name().to_string_lossy().into_owned();
            if name.starts_with("partner-")
                && name.ends_with(".sqlite3")
                && item.file_type().map_err(error)?.is_file()
            {
                files.push(BackupFile {
                    name,
                    bytes: item.metadata().map_err(error)?.len(),
                });
            }
        }
        files.sort_by(|a, b| b.name.cmp(&a.name));
        Ok(files)
    }
    pub fn backup(&self, folder: &Path) -> Result<String> {
        std::fs::create_dir_all(folder).map_err(error)?;
        let name = format!(
            "partner-{}-{}.sqlite3",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(error)?
                .as_millis(),
            uuid::Uuid::new_v4()
        );
        let final_path = folder.join(&name);
        let staging = final_path.with_extension("partial");
        let mut target = Connection::open(&staging).map_err(error)?;
        rusqlite::backup::Backup::new(&self.connection, &mut target)
            .map_err(error)?
            .run_to_completion(128, Duration::from_millis(10), None)
            .map_err(error)?;
        Self::validate(&target)?;
        drop(target);
        std::fs::rename(staging, final_path).map_err(error)?;
        Ok(name)
    }
    fn backup_path(folder: &Path, name: &str) -> Result<PathBuf> {
        if name.is_empty()
            || name.contains(['/', '\\', ':'])
            || !name.ends_with(".sqlite3")
            || name.starts_with('.')
        {
            return Err("请选择列表中的备份文件".into());
        }
        let path = folder.join(name);
        let meta = std::fs::symlink_metadata(&path).map_err(error)?;
        if !meta.is_file() || meta.file_type().is_symlink() {
            return Err("请选择普通备份文件".into());
        }
        Ok(path)
    }
    pub fn backup_settings(folder: &Path, name: &str) -> Result<Settings> {
        let path = Self::backup_path(folder, name)?;
        let source =
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(error)?;
        Self::validate(&source)?;
        let value: String = source
            .query_row(
                "SELECT value_json FROM settings WHERE key='desktop'",
                [],
                |r| r.get(0),
            )
            .map_err(error)?;
        serde_json::from_str(&value).map_err(error)
    }
    pub fn restore(&mut self, folder: &Path, name: &str) -> Result<String> {
        let path = Self::backup_path(folder, name)?;
        let source =
            Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY).map_err(error)?;
        Self::validate(&source)?;
        let safety = self.backup(folder)?;
        let restore = {
            let backup =
                rusqlite::backup::Backup::new(&source, &mut self.connection).map_err(error)?;
            backup
                .run_to_completion(128, Duration::from_millis(10), None)
                .map_err(error)
        }
        .and_then(|_| Self::migrate(&mut self.connection))
        .and_then(|_| Self::validate(&self.connection));
        if let Err(e) = restore {
            let rollback =
                Connection::open_with_flags(folder.join(&safety), OpenFlags::SQLITE_OPEN_READ_ONLY)
                    .map_err(error)?;
            rusqlite::backup::Backup::new(&rollback, &mut self.connection)
                .map_err(error)?
                .run_to_completion(128, Duration::from_millis(10), None)
                .map_err(error)?;
            return Err(format!("恢复未完成，已还原恢复前的数据：{e}"));
        }
        Ok(safety)
    }
}

#[derive(Serialize)]
pub struct BackupRecord {
    pub id: String,
    pub title: String,
    pub content: String,
    pub exists: bool,
}
fn record_key(table: &str) -> Result<&'static str> {
    match table {
        "goals" | "key_results" | "tasks" | "ideas" | "knowledge_entries" | "time_entries" => {
            Ok("id")
        }
        "daily_reviews" => Ok("review_date"),
        "drafts" => Ok("module"),
        _ => Err("请选择有效的记录类型".into()),
    }
}
impl Database {
    pub fn backup_records(
        &self,
        folder: &Path,
        name: &str,
        table: &str,
    ) -> Result<Vec<BackupRecord>> {
        let key = record_key(table)?;
        let source = Connection::open_with_flags(
            Self::backup_path(folder, name)?,
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(error)?;
        Self::validate(&source)?;
        let title = if table == "daily_reviews" {
            "review_date"
        } else if table == "ideas" || table == "time_entries" {
            "substr(content,1,80)"
        } else {
            "title"
        };
        let content = match table {
            "goals" => "description",
            "tasks" => "notes",
            "key_results" => "title",
            "daily_reviews" => "summary",
            _ => "content",
        };
        let mut stmt = source
            .prepare(&format!("SELECT {key},{title},{content} FROM {table}"))
            .map_err(error)?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(error)?;
        let mut result = Vec::new();
        for row in rows {
            let (id, title, content) = row.map_err(error)?;
            let exists = self
                .connection
                .query_row(
                    &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE {key}=?1)"),
                    [&id],
                    |r| r.get(0),
                )
                .map_err(error)?;
            result.push(BackupRecord {
                id,
                title,
                content,
                exists,
            });
        }
        Ok(result)
    }
    pub fn restore_record(
        &mut self,
        folder: &Path,
        name: &str,
        table: &str,
        id: &str,
        mode: &str,
    ) -> Result<String> {
        let key = record_key(table)?;
        if !["keep", "copy", "replace"].contains(&mode) {
            return Err("请选择恢复方式".into());
        }
        if (table == "drafts" || table == "daily_reviews") && mode == "copy" {
            return Err("每个模块只有一份草稿，请选择覆盖当前草稿".into());
        }
        let source = Connection::open_with_flags(
            Self::backup_path(folder, name)?,
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )
        .map_err(error)?;
        Self::validate(&source)?;
        let mut statement = source
            .prepare(&format!("SELECT * FROM {table} WHERE {key}=?1"))
            .map_err(error)?;
        let columns: Vec<String> = statement.column_names().map(|s| s.to_string()).collect();
        let mut values: Vec<rusqlite::types::Value> = statement
            .query_row([id], |r| (0..columns.len()).map(|i| r.get(i)).collect())
            .map_err(error)?;
        let exists: bool = self
            .connection
            .query_row(
                &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE {key}=?1)"),
                [id],
                |r| r.get(0),
            )
            .map_err(error)?;
        if exists && mode == "keep" {
            return Err("当前已有这条记录，请选择另存副本或替换此条".into());
        }
        let restored_id = if mode == "copy" {
            uuid::Uuid::new_v4().to_string()
        } else {
            id.to_string()
        };
        values[columns
            .iter()
            .position(|c| c == key)
            .ok_or("备份字段缺失")?] = restored_id.clone().into();
        if table == "time_entries" && mode == "copy" {
            if let Some(i) = columns.iter().position(|c| c == "session_key") {
                values[i] = rusqlite::types::Value::Null;
            }
        }
        // Preserve only links that still exist; required key-result goals must be restored first.
        for (column, target) in [
            ("task_id", "tasks"),
            ("category_id", "activity_categories"),
            ("parent_id", "goals"),
            ("goal_id", "goals"),
            ("key_result_id", "key_results"),
            ("converted_task_id", "tasks"),
        ] {
            if let Some(index) = columns.iter().position(|c| c == column) {
                if let rusqlite::types::Value::Text(ref link) = values[index] {
                    let present: bool = self
                        .connection
                        .query_row(
                            &format!("SELECT EXISTS(SELECT 1 FROM {target} WHERE id=?1)"),
                            [link],
                            |r| r.get(0),
                        )
                        .map_err(error)?;
                    if !present {
                        if table == "key_results" && column == "goal_id" {
                            return Err("请先找回此关键结果所属的目标".into());
                        }
                        values[index] = rusqlite::types::Value::Null;
                    }
                }
            }
        }
        self.backup(folder)?;
        let placeholders = (1..=columns.len())
            .map(|i| format!("?{i}"))
            .collect::<Vec<_>>()
            .join(",");
        let update = columns
            .iter()
            .filter(|c| c.as_str() != key)
            .map(|c| format!("{c}=excluded.{c}"))
            .collect::<Vec<_>>()
            .join(",");
        let tx = self.connection.transaction().map_err(error)?;
        tx.execute(&format!("INSERT INTO {table} ({}) VALUES ({placeholders}) ON CONFLICT({key}) DO UPDATE SET {update}",columns.join(",")),rusqlite::params_from_iter(values)).map_err(error)?;
        tx.commit().map_err(error)?;
        Ok(restored_id)
    }
}
