use super::database::Database;
use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime};
use rusqlite::{params, OptionalExtension};
use serde::Serialize;
#[derive(Serialize)]
pub struct Knowledge {
    pub id: String,
    pub title: String,
    pub content: String,
    pub record_date: String,
}
#[derive(Serialize)]
pub struct Reminder {
    pub enabled: bool,
    pub time: String,
    pub next_fire_at: Option<String>,
}
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
impl Database {
    pub fn list_knowledge(&self, date: Option<&str>) -> Result<Vec<Knowledge>> {
        let mut s=self.connection.prepare("SELECT id,title,content,record_date FROM knowledge_entries WHERE (?1 IS NULL OR record_date=?1) ORDER BY record_date DESC,created_at DESC,id LIMIT 500").map_err(err)?;
        let rows = s
            .query_map([date], |r| {
                Ok(Knowledge {
                    id: r.get(0)?,
                    title: r.get(1)?,
                    content: r.get(2)?,
                    record_date: r.get(3)?,
                })
            })
            .map_err(err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)
    }
    pub fn save_knowledge(
        &mut self,
        id: Option<&str>,
        title: &str,
        content: &str,
        date: &str,
    ) -> Result<String> {
        if title.trim().is_empty() || content.trim().is_empty() {
            return Err("请填写标题和正文".into());
        }
        if title.chars().count() > 200 || content.chars().count() > 100000 {
            return Err("标题最多200字，正文最多100000字".into());
        }
        if NaiveDate::parse_from_str(date, "%Y-%m-%d")
            .map(|d| d.to_string() != date)
            .unwrap_or(true)
        {
            return Err("请选择有效的记录日期".into());
        }
        let key = id
            .map(str::to_owned)
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let tx = self.connection.transaction().map_err(err)?;
        if id.is_some() {
            let count=tx.execute("UPDATE knowledge_entries SET title=?1,content=?2,record_date=?3,updated_at=CURRENT_TIMESTAMP WHERE id=?4",params![title.trim(),content,date,key]).map_err(err)?;
            if count == 0 {
                return Err("记录已删除，请另存为新记录".into());
            }
        } else {
            tx.execute(
                "INSERT INTO knowledge_entries(id,title,content,record_date) VALUES(?1,?2,?3,?4)",
                params![key, title.trim(), content, date],
            )
            .map_err(err)?;
            tx.execute("DELETE FROM drafts WHERE module='knowledge'", [])
                .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(key)
    }
    pub fn delete_knowledge(&mut self, id: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM knowledge_entries WHERE id=?1", [id])
            .map_err(err)?;
        Ok(())
    }
    pub fn get_reminder(&self) -> Result<Reminder> {
        self.connection
            .query_row(
                "SELECT enabled,local_time,next_fire_at FROM reminders WHERE id='knowledge-daily'",
                [],
                |r| {
                    Ok(Reminder {
                        enabled: r.get(0)?,
                        time: r.get(1)?,
                        next_fire_at: r.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(err)
            .map(|v| {
                v.unwrap_or(Reminder {
                    enabled: false,
                    time: "21:30".into(),
                    next_fire_at: None,
                })
            })
    }
    pub fn set_reminder(&mut self, enabled: bool, time: &str) -> Result<()> {
        if NaiveTime::parse_from_str(time, "%H:%M")
            .map(|t| t.format("%H:%M").to_string() != time)
            .unwrap_or(true)
        {
            return Err("请选择有效的提醒时间".into());
        }
        self.connection.execute("INSERT INTO reminders(id,kind,local_time,enabled) VALUES('knowledge-daily','knowledge',?1,?2) ON CONFLICT(id) DO UPDATE SET local_time=excluded.local_time,enabled=excluded.enabled,next_fire_at=NULL",params![time,enabled]).map_err(err)?;
        Ok(())
    }
    pub fn claim_reminder(&mut self, now: &DateTime<FixedOffset>) -> Result<bool> {
        let config = self.get_reminder()?;
        if !config.enabled {
            return Ok(false);
        }
        if let Some(next) = config.next_fire_at {
            if DateTime::parse_from_rfc3339(&next).map_err(err)? > *now {
                return Ok(false);
            }
        } else if now.format("%H:%M").to_string() < config.time {
            return Ok(false);
        }
        let date = now.format("%Y-%m-%d").to_string();
        let tx = self.connection.transaction().map_err(err)?;
        let done: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM knowledge_entries WHERE record_date=?1)",
                [&date],
                |r| r.get(0),
            )
            .map_err(err)?;
        if done {
            return Ok(false);
        }
        let count=tx.execute("INSERT OR IGNORE INTO reminder_deliveries(id,reminder_id,occurrence_date,status,attempted_at) VALUES(?1,'knowledge-daily',?2,'attempted',?3)",params![uuid::Uuid::new_v4().to_string(),date,now.to_rfc3339()]).map_err(err)?;
        if count == 1 {
            tx.execute(
                "UPDATE reminders SET next_fire_at=NULL WHERE id='knowledge-daily'",
                [],
            )
            .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(count == 1)
    }
    pub fn snooze_reminder(&mut self) -> Result<()> {
        let now = chrono::Local::now();
        let next = (now + chrono::Duration::minutes(10)).to_rfc3339();
        let tx = self.connection.transaction().map_err(err)?;
        tx.execute(
            "UPDATE reminders SET next_fire_at=?1 WHERE id='knowledge-daily'",
            [next],
        )
        .map_err(err)?;
        tx.execute("DELETE FROM reminder_deliveries WHERE reminder_id='knowledge-daily' AND occurrence_date=?1",[now.format("%Y-%m-%d").to_string()]).map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(())
    }
    pub fn finish_delivery(&self, date: &str, error: Option<&str>) -> Result<()> {
        self.connection.execute("UPDATE reminder_deliveries SET status=?1,error=?2 WHERE reminder_id='knowledge-daily' AND occurrence_date=?3",params![if error.is_some(){"failed"}else{"sent"},error,date]).map_err(err)?;
        Ok(())
    }
}
