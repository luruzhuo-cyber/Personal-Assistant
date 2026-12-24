use super::database::Database;
use serde_json::{json, Map, Value};
use std::{io::Write, path::Path};
impl Database {
    pub fn export_data(&mut self, folder: &Path, format: &str) -> Result<String, String> {
        if !["json", "md"].contains(&format) {
            return Err("请选择JSON或Markdown格式".into());
        }
        let tx = self.connection.transaction().map_err(|e| e.to_string())?;
        let mut tables = Map::new();
        for table in [
            "goals",
            "key_results",
            "tasks",
            "ideas",
            "knowledge_entries",
            "time_entries",
            "daily_reviews",
            "activity_categories",
            "settings",
            "drafts",
            "reminders",
            "reminder_deliveries",
            "schema_migrations",
        ] {
            let mut stmt = tx
                .prepare(&format!("SELECT * FROM {table} ORDER BY rowid"))
                .map_err(|e| e.to_string())?;
            let columns: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();
            let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
            let mut records = Vec::new();
            while let Some(row) = rows.next().map_err(|e| e.to_string())? {
                let mut record = Map::new();
                for (i, key) in columns.iter().enumerate() {
                    let value = match row.get_ref(i).map_err(|e| e.to_string())? {
                        rusqlite::types::ValueRef::Null => Value::Null,
                        rusqlite::types::ValueRef::Integer(v) => json!(v),
                        rusqlite::types::ValueRef::Real(v) => json!(v),
                        rusqlite::types::ValueRef::Text(v) => {
                            Value::String(String::from_utf8(v.to_vec()).map_err(|e| e.to_string())?)
                        }
                        rusqlite::types::ValueRef::Blob(_) => {
                            return Err("导出遇到未知二进制字段".into())
                        }
                    };
                    record.insert(key.clone(), value);
                }
                records.push(Value::Object(record));
            }
            tables.insert(table.into(), Value::Array(records));
        }
        let version: i64 = tx
            .query_row("PRAGMA user_version", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        let data = json!({"application":"Partner","export_version":1,"schema_version":version,"exported_at":chrono::Utc::now().to_rfc3339(),"tables":tables});
        let body = if format == "json" {
            serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?
        } else {
            let mut text = String::from("# Partner 数据导出\n\n");
            for (key, label) in [
                ("goals", "长期规划"),
                ("tasks", "每日任务"),
                ("ideas", "灵感记录"),
                ("knowledge_entries", "知识内化"),
                ("time_entries", "时间记录"),
                ("daily_reviews", "每日复盘"),
                ("key_results", "关键结果"),
                ("activity_categories", "活动分类"),
                ("settings", "设置与灵感分类"),
                ("drafts", "草稿"),
                ("reminders", "提醒"),
                ("reminder_deliveries", "提醒记录"),
                ("schema_migrations", "数据版本"),
            ] {
                text.push_str(&format!("## {label}\n\n"));
                for record in data["tables"][key].as_array().unwrap() {
                    let heading = record["title"]
                        .as_str()
                        .or(record["review_date"].as_str())
                        .or(record["record_date"].as_str())
                        .unwrap_or("记录");
                    text.push_str(&format!("### {}\n\n", heading.replace(['\n', '\r'], " ")));
                    for field in ["description", "content", "notes", "summary"] {
                        if let Some(content) = record[field].as_str() {
                            if !content.is_empty() {
                                text.push_str(content);
                                text.push_str("\n\n");
                            }
                        }
                    }
                    for (field, label) in [
                        ("planned_date", "计划日期"),
                        ("record_date", "记录日期"),
                        ("review_date", "复盘日期"),
                        ("status", "状态"),
                        ("score", "评分"),
                        ("parent_id", "上级目标ID"),
                        ("task_id", "关联任务ID"),
                        ("goal_id", "关联目标ID"),
                        ("source_url", "来源"),
                    ] {
                        if !record[field].is_null() {
                            text.push_str(&format!(
                                "- {}：{}\n",
                                label,
                                record[field]
                                    .as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| record[field].to_string())
                            ));
                        }
                    }
                    text.push_str("\n<details>\n<summary>完整字段</summary>\n\n");
                    let serialized =
                        serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
                    let fence = "`".repeat(
                        serialized
                            .lines()
                            .map(|l| l.chars().take_while(|c| *c == '`').count())
                            .max()
                            .unwrap_or(0)
                            .max(2)
                            + 1,
                    );
                    text.push_str(&format!(
                        "{fence}json\n{serialized}\n{fence}\n\n</details>\n\n"
                    ));
                }
            }
            text
        };
        std::fs::create_dir_all(folder).map_err(|e| format!("无法创建导出目录：{e}"))?;
        let path = folder.join(format!(
            "partner-{}-{}.{}",
            chrono::Local::now().format("%Y%m%d-%H%M%S"),
            uuid::Uuid::new_v4(),
            format
        ));
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .map_err(|e| format!("无法创建导出文件：{e}"))?;
        file.write_all(body.as_bytes())
            .and_then(|_| file.sync_all())
            .map_err(|e| format!("导出写入失败：{e}"))?;
        Ok(path.to_string_lossy().into_owned())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn export_preserves_unicode_relationships_and_all_tables() {
        let dir = std::env::temp_dir().join(format!("partner-export-{}", uuid::Uuid::new_v4()));
        let mut db = Database::open(&dir.join("data.sqlite3")).unwrap();
        db.save_idea(None, "中文灵感\n```示例", Some("https://example.com"))
            .unwrap();
        db.save_draft("knowledge", "草稿", "待整理").unwrap();
        let json = db.export_data(&dir, "json").unwrap();
        let data: Value = serde_json::from_slice(&std::fs::read(json).unwrap()).unwrap();
        assert_eq!(data["tables"].as_object().unwrap().len(), 13);
        assert_eq!(data["tables"]["ideas"][0]["content"], "中文灵感\n```示例");
        let md = db.export_data(&dir, "md").unwrap();
        let text = std::fs::read_to_string(md).unwrap();
        assert!(text.contains("知识内化"));
        assert!(text.contains("待整理"));
        assert!(db.export_data(&dir, "exe").is_err());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

impl Database {
    pub fn appearance(&self) -> Result<Option<Value>, String> {
        use rusqlite::OptionalExtension;
        let value: Option<String> = self
            .connection
            .query_row(
                "SELECT value_json FROM settings WHERE key='appearance'",
                [],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        value
            .map(|v| serde_json::from_str(&v).map_err(|e| e.to_string()))
            .transpose()
    }
    pub fn save_appearance(&mut self, value: Value) -> Result<(), String> {
        if !["dark", "light", "system"].contains(&value["theme"].as_str().unwrap_or(""))
            || !["auto", "solid", "glass"].contains(&value["material"].as_str().unwrap_or(""))
        {
            return Err("请选择有效的外观设置".into());
        }
        self.connection.execute("INSERT INTO settings(key,value_json) VALUES('appearance',?1) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json",[value.to_string()]).map_err(|e|e.to_string())?;
        Ok(())
    }
}
