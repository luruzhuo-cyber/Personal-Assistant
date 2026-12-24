use super::database::Database;
use chrono::{Duration, Local, NaiveDate, TimeZone};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn date(day: &str) -> Result<()> {
    if NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .map(|d| d.to_string() == day)
        .unwrap_or(false)
    {
        Ok(())
    } else {
        Err("请选择有效日期".into())
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Review {
    pub review_date: String,
    pub score: Option<i64>,
    pub summary: String,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct EntryInput {
    pub id: Option<String>,
    pub starts_at: i64,
    pub ends_at: i64,
    pub content: String,
    pub task_id: Option<String>,
    pub category_id: Option<String>,
    #[serde(default)]
    pub goal_id: Option<String>,
}
#[derive(Serialize)]
pub struct Entry {
    pub id: String,
    pub record_date: String,
    pub starts_at: i64,
    pub ends_at: i64,
    pub content: String,
    pub task_id: Option<String>,
    pub category_id: Option<String>,
    pub goal_id: Option<String>,
    pub source: String,
    pub running: bool,
}
#[derive(Serialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub color: String,
}
// Split at local civil midnight; keep full Unix timestamps in storage.
pub(crate) fn segments(start: i64, end: i64) -> Result<Vec<(String, i64, i64)>> {
    if end <= start || end - start > 7 * 86400 {
        return Err("结束时间须晚于开始时间，每次记录最多7天".into());
    }
    let mut result = Vec::new();
    let mut cursor = start;
    while cursor < end {
        let local = Local
            .timestamp_opt(cursor, 0)
            .single()
            .ok_or("时间超出有效范围")?;
        let next = (local.date_naive() + Duration::days(1))
            .and_hms_opt(0, 0, 0)
            .ok_or("无效时间")?
            .and_local_timezone(Local)
            .earliest()
            .ok_or("无法确定当天时间边界")?
            .timestamp();
        let stop = end.min(next);
        if stop <= cursor {
            return Err("无效时间边界".into());
        }
        result.push((local.format("%Y-%m-%d").to_string(), cursor, stop));
        cursor = stop;
    }
    Ok(result)
}
pub fn record_timer(c: &Connection, task: &str, start: i64, end: i64) -> Result<()> {
    if end <= start {
        return Ok(());
    }
    let title: Option<String> = c
        .query_row("SELECT title FROM tasks WHERE id=?1", [task], |r| r.get(0))
        .optional()
        .map_err(err)?;
    if let Some(title) = title {
        // Long sessions can span app restarts. Chunk to avoid the manual-entry duration bound.
        let mut cursor = start;
        while cursor < end {
            let limit = (cursor + 7 * 86400).min(end);
            for (day, a, b) in segments(cursor, limit)? {
                let key = format!("{task}:{start}:{a}");
                c.execute("INSERT INTO time_entries(id,record_date,starts_at,ends_at,content,task_id,source,session_key) VALUES(?1,?2,?3,?4,?5,?6,'timer',?7) ON CONFLICT(session_key) DO NOTHING",params![uuid::Uuid::new_v4().to_string(),day,a,b,title,task,key]).map_err(err)?;
            }
            cursor = limit;
        }
    }
    Ok(())
}
impl Database {
    pub fn daily_review(&self, day: &str) -> Result<Review> {
        date(day)?;
        Ok(self
            .connection
            .query_row(
                "SELECT review_date,score,summary FROM daily_reviews WHERE review_date=?1",
                [day],
                |r| {
                    Ok(Review {
                        review_date: r.get(0)?,
                        score: r.get(1)?,
                        summary: r.get(2)?,
                    })
                },
            )
            .optional()
            .map_err(err)?
            .unwrap_or(Review {
                review_date: day.into(),
                score: None,
                summary: String::new(),
            }))
    }
    pub fn save_daily_review(&mut self, input: Review) -> Result<()> {
        date(&input.review_date)?;
        if input.score.is_some_and(|s| !(1..=10).contains(&s)) {
            return Err("评分请选择1至10分".into());
        }
        if input.summary.chars().count() > 10000 {
            return Err("今日总结最多10000字".into());
        }
        self.connection.execute("INSERT INTO daily_reviews(id,review_date,score,summary) VALUES(?1,?2,?3,?4) ON CONFLICT(review_date) DO UPDATE SET score=excluded.score,summary=excluded.summary,updated_at=CURRENT_TIMESTAMP",params![uuid::Uuid::new_v4().to_string(),input.review_date,input.score,input.summary]).map_err(err)?;
        Ok(())
    }
    pub fn activity_categories(&self) -> Result<Vec<Category>> {
        let mut s = self
            .connection
            .prepare("SELECT id,name,color FROM activity_categories ORDER BY rowid")
            .map_err(err)?;
        let rows = s
            .query_map([], |r| {
                Ok(Category {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    color: r.get(2)?,
                })
            })
            .map_err(err)?;
        rows.collect::<rusqlite::Result<_>>().map_err(err)
    }
    pub fn time_entries(&self, day: &str) -> Result<Vec<Entry>> {
        date(day)?;
        let mut s=self.connection.prepare("SELECT id,record_date,starts_at,ends_at,content,task_id,category_id,source,goal_id FROM time_entries WHERE record_date=?1 ORDER BY starts_at,id").map_err(err)?;
        let rows = s
            .query_map([day], |r| {
                Ok(Entry {
                    id: r.get(0)?,
                    record_date: r.get(1)?,
                    starts_at: r.get(2)?,
                    ends_at: r.get(3)?,
                    content: r.get(4)?,
                    task_id: r.get(5)?,
                    category_id: r.get(6)?,
                    goal_id: r.get(8)?,
                    source: r.get(7)?,
                    running: false,
                })
            })
            .map_err(err)?;
        let mut entries = rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
        let now = chrono::Utc::now().timestamp();
        for timer in self.timers()? {
            if let Some(start) = timer.running_since {
                if now > start {
                    let title: Option<String> = self
                        .connection
                        .query_row(
                            "SELECT title FROM tasks WHERE id=?1",
                            [&timer.task_id],
                            |r| r.get(0),
                        )
                        .optional()
                        .map_err(err)?;
                    if let Some(title) = title {
                        // Query only this day, even for a timer running for months.
                        let local_day = NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(err)?;
                        let a = local_day
                            .and_hms_opt(0, 0, 0)
                            .unwrap()
                            .and_local_timezone(Local)
                            .earliest()
                            .ok_or("无效日期")?
                            .timestamp()
                            .max(start);
                        let b = (local_day + Duration::days(1))
                            .and_hms_opt(0, 0, 0)
                            .unwrap()
                            .and_local_timezone(Local)
                            .earliest()
                            .ok_or("无效日期")?
                            .timestamp()
                            .min(now);
                        if b > a {
                            entries.push(Entry {
                                id: format!("live:{}", timer.task_id),
                                record_date: day.into(),
                                starts_at: a,
                                ends_at: b,
                                content: title,
                                task_id: Some(timer.task_id.clone()),
                                category_id: None,
                                goal_id: None,
                                source: "timer".into(),
                                running: true,
                            });
                        }
                    }
                }
            }
        }
        entries.sort_by_key(|e| e.starts_at);
        Ok(entries)
    }
    pub fn save_time_entry(&mut self, input: EntryInput) -> Result<Vec<String>> {
        if input.content.trim().is_empty() || input.content.chars().count() > 10000 {
            return Err("请填写1至10000字的事件内容".into());
        }
        if input.task_id.is_some() && input.goal_id.is_some() {
            return Err("请选择一个关联对象".into());
        }
        let parts = segments(input.starts_at, input.ends_at)?;
        let tx = self.connection.transaction().map_err(err)?;
        for (table, id) in [
            ("tasks", input.task_id.as_deref()),
            ("activity_categories", input.category_id.as_deref()),
            ("goals", input.goal_id.as_deref()),
        ] {
            if let Some(id) = id {
                let exists: bool = tx
                    .query_row(
                        &format!("SELECT EXISTS(SELECT 1 FROM {table} WHERE id=?1)"),
                        [id],
                        |r| r.get(0),
                    )
                    .map_err(err)?;
                if !exists {
                    return Err("关联任务或分类已删除，请重新选择".into());
                }
            }
        }
        let (source, session): (String, Option<String>) = if let Some(id) = &input.id {
            tx.query_row(
                "SELECT source,session_key FROM time_entries WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(|_| "这条记录已删除，请刷新后重试".to_string())?
        } else {
            ("manual".into(), None)
        };
        if let Some(id) = &input.id {
            tx.execute("DELETE FROM time_entries WHERE id=?1", [id])
                .map_err(err)?;
        }
        let mut ids = Vec::new();
        for (i, (day, a, b)) in parts.into_iter().enumerate() {
            let id = if i == 0 {
                input
                    .id
                    .clone()
                    .unwrap_or_else(|| uuid::Uuid::new_v4().to_string())
            } else {
                uuid::Uuid::new_v4().to_string()
            };
            tx.execute("INSERT INTO time_entries(id,record_date,starts_at,ends_at,content,task_id,category_id,source,session_key,goal_id) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",params![id,day,a,b,input.content.trim(),input.task_id,input.category_id,source,if i==0{session.as_deref()}else{None},input.goal_id]).map_err(err)?;
            ids.push(id);
        }
        tx.commit().map_err(err)?;
        Ok(ids)
    }
    pub fn delete_time_entry(&mut self, id: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM time_entries WHERE id=?1", [id])
            .map_err(err)?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::planning::TaskInput;
    fn setup() -> (std::path::PathBuf, Database) {
        let dir = std::env::temp_dir().join(format!("partner-daily-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        (dir, db)
    }
    fn stamp(day: u32, h: u32, m: u32) -> i64 {
        Local
            .with_ymd_and_hms(2026, 12, day, h, m, 0)
            .single()
            .unwrap()
            .timestamp()
    }
    fn entry() -> EntryInput {
        EntryInput {
            id: None,
            starts_at: stamp(13, 9, 0),
            ends_at: stamp(13, 10, 30),
            content: "整理实验记录".into(),
            task_id: None,
            category_id: Some("work".into()),
            goal_id: None,
        }
    }
    fn task(db: &mut Database, name: &str) -> String {
        db.save_task(TaskInput {
            id: None,
            goal_id: None,
            title: name.into(),
            notes: "".into(),
            planned_date: "2026-12-13".into(),
            status: "pending".into(),
        })
        .unwrap()
    }
    #[test]
    fn manual_review_crud_reopen_and_validation() {
        let (dir, mut db) = setup();
        let ids = db.save_time_entry(entry()).unwrap();
        db.save_daily_review(Review {
            review_date: "2026-12-13".into(),
            score: Some(8),
            summary: "完成了重要工作".into(),
        })
        .unwrap();
        let mut bad = entry();
        bad.ends_at = bad.starts_at;
        assert!(db.save_time_entry(bad).is_err());
        let mut bad = entry();
        bad.category_id = Some("missing".into());
        assert!(db.save_time_entry(bad).is_err());
        assert!(db
            .save_daily_review(Review {
                review_date: "2026-12-13".into(),
                score: Some(11),
                summary: "".into()
            })
            .is_err());
        drop(db);
        let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        assert_eq!(db.daily_review("2026-12-13").unwrap().score, Some(8));
        let mut edited = entry();
        edited.id = Some(ids[0].clone());
        edited.content = "修改记录".into();
        db.save_time_entry(edited).unwrap();
        assert_eq!(
            db.time_entries("2026-12-13").unwrap()[0].content,
            "修改记录"
        );
        db.delete_time_entry(&ids[0]).unwrap();
        assert!(db.time_entries("2026-12-13").unwrap().is_empty());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn cross_midnight_backup_and_selective_restore() {
        let (dir, mut db) = setup();
        let mut input = entry();
        input.starts_at = stamp(13, 23, 30);
        input.ends_at = stamp(14, 0, 30);
        let ids = db.save_time_entry(input).unwrap();
        assert_eq!(ids.len(), 2);
        assert_eq!(
            db.time_entries("2026-12-13").unwrap()[0].ends_at,
            stamp(14, 0, 0)
        );
        assert_eq!(
            db.time_entries("2026-12-14").unwrap()[0].starts_at,
            stamp(14, 0, 0)
        );
        db.save_daily_review(Review {
            review_date: "2026-12-13".into(),
            score: Some(9),
            summary: "复盘原文".into(),
        })
        .unwrap();
        let backup = db.backup(&dir).unwrap();
        db.delete_time_entry(&ids[0]).unwrap();
        db.save_time_entry(entry()).unwrap();
        db.restore_record(&dir, &backup, "time_entries", &ids[0], "keep")
            .unwrap();
        assert_eq!(db.time_entries("2026-12-13").unwrap().len(), 2);
        db.save_daily_review(Review {
            review_date: "2026-12-13".into(),
            score: Some(2),
            summary: "修改".into(),
        })
        .unwrap();
        db.restore_record(&dir, &backup, "daily_reviews", "2026-12-13", "replace")
            .unwrap();
        assert_eq!(db.daily_review("2026-12-13").unwrap().score, Some(9));
        db.restore(&dir, &backup).unwrap();
        assert_eq!(db.time_entries("2026-12-13").unwrap().len(), 1);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn timer_sessions_atomic_idempotent_restart_and_task_delete() {
        let (dir, mut db) = setup();
        let a = task(&mut db, "任务A");
        let b = task(&mut db, "任务B");
        let start = stamp(13, 23, 30);
        db.timer_change(&a, true, start).unwrap();
        drop(db);
        let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        db.timer_change(&a, false, stamp(14, 0, 30)).unwrap();
        db.timer_change(&a, false, stamp(14, 0, 31)).unwrap();
        assert_eq!(db.time_entries("2026-12-13").unwrap().len(), 1);
        assert_eq!(db.time_entries("2026-12-14").unwrap().len(), 1);
        db.timer_change(&a, true, stamp(14, 1, 0)).unwrap();
        db.timer_change(&b, true, stamp(14, 1, 10)).unwrap();
        assert_eq!(
            db.time_entries("2026-12-14")
                .unwrap()
                .iter()
                .filter(|e| !e.running)
                .count(),
            2
        );
        db.connection.execute_batch("CREATE TRIGGER fail_time_entry BEFORE INSERT ON time_entries BEGIN SELECT RAISE(ABORT,'模拟保存失败'); END;").unwrap();
        assert!(db.timer_change(&b, false, stamp(14, 1, 20)).is_err());
        assert_eq!(
            db.timers()
                .unwrap()
                .iter()
                .find(|t| t.task_id == b)
                .unwrap()
                .running_since,
            Some(stamp(14, 1, 10))
        );
        db.connection
            .execute_batch("DROP TRIGGER fail_time_entry;")
            .unwrap();
        db.timer_change(&b, false, stamp(14, 1, 20)).unwrap();
        assert_eq!(db.time_entries("2026-12-14").unwrap().len(), 3);
        db.delete_task(&a).unwrap();
        assert!(db
            .time_entries("2026-12-14")
            .unwrap()
            .iter()
            .filter(|e| e.content == "任务A")
            .all(|e| e.task_id.is_none()));
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn migrate_v1_and_restore_old_backup() {
        let dir = std::env::temp_dir().join(format!("partner-v1-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("partner-old.sqlite3");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(include_str!("../../migrations/001_initial.sql"))
            .unwrap();
        c.execute(
            "INSERT INTO ideas(id,content) VALUES('old','保留旧数据')",
            [],
        )
        .unwrap();
        drop(c);
        let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        db.restore(&dir, "partner-old.sqlite3").unwrap();
        assert_eq!(db.version().unwrap(), 4);
        assert_eq!(db.list_ideas("all").unwrap()[0].content, "保留旧数据");
        assert_eq!(db.activity_categories().unwrap().len(), 5);
        drop(db);
        let db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        assert_eq!(
            db.connection
                .query_row("SELECT count(*) FROM schema_migrations", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            4
        );
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod live_tests {
    use super::*;
    #[test]
    fn running_preview_is_not_persisted_or_counted_twice() {
        let dir = std::env::temp_dir().join(format!("partner-live-{}", uuid::Uuid::new_v4()));
        let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        let id = db
            .save_task(crate::storage::planning::TaskInput {
                id: None,
                goal_id: None,
                title: "正在投入".into(),
                notes: "".into(),
                planned_date: Local::now().format("%Y-%m-%d").to_string(),
                status: "pending".into(),
            })
            .unwrap();
        let now = chrono::Utc::now().timestamp();
        db.timer_change(&id, true, now - 60).unwrap();
        let day = Local::now().format("%Y-%m-%d").to_string();
        let rows = db.time_entries(&day).unwrap();
        assert!(rows.iter().any(|e| e.running));
        assert_eq!(
            db.connection
                .query_row("SELECT count(*) FROM time_entries", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            0
        );
        db.timer_change(&id, false, now).unwrap();
        let rows = db.time_entries(&day).unwrap();
        assert!(rows.iter().all(|e| !e.running));
        let count = rows.len();
        db.timer_change(&id, false, now + 1).unwrap();
        assert_eq!(db.time_entries(&day).unwrap().len(), count);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
#[cfg(test)]
mod goal_link_tests {
    use super::*;
    #[test]
    fn goal_link_persists_restores_and_clears_on_goal_delete() {
        let dir =
            std::env::temp_dir().join(format!("partner-goal-record-{}", uuid::Uuid::new_v4()));
        let path = dir.join("partner.sqlite3");
        let mut db = Database::open(&path).unwrap();
        let goal = db
            .save_goal(crate::storage::planning::GoalInput {
                id: None,
                parent_id: None,
                title: "长期计划".into(),
                description: "".into(),
                period_type: "year".into(),
                start_date: None,
                end_date: None,
                status: "active".into(),
            })
            .unwrap();
        let input = EntryInput {
            id: None,
            starts_at: Local
                .with_ymd_and_hms(2026, 12, 13, 9, 0, 0)
                .single()
                .unwrap()
                .timestamp(),
            ends_at: Local
                .with_ymd_and_hms(2026, 12, 13, 10, 0, 0)
                .single()
                .unwrap()
                .timestamp(),
            content: "为长期计划投入".into(),
            task_id: None,
            goal_id: Some(goal.clone()),
            category_id: None,
        };
        let ids = db.save_time_entry(input.clone()).unwrap();
        let backup = db.backup(&dir).unwrap();
        drop(db);
        let mut db = Database::open(&path).unwrap();
        assert_eq!(
            db.time_entries("2026-12-13").unwrap()[0].goal_id.as_deref(),
            Some(goal.as_str())
        );
        let mut bad = input.clone();
        bad.goal_id = Some("missing".into());
        assert!(db.save_time_entry(bad).is_err());
        let mut bad = input;
        bad.task_id = Some("both".into());
        assert!(db.save_time_entry(bad).is_err());
        db.delete_time_entry(&ids[0]).unwrap();
        db.restore_record(&dir, &backup, "time_entries", &ids[0], "keep")
            .unwrap();
        assert_eq!(
            db.time_entries("2026-12-13").unwrap()[0].goal_id.as_deref(),
            Some(goal.as_str())
        );
        db.delete_goal(&goal).unwrap();
        assert!(db.time_entries("2026-12-13").unwrap()[0].goal_id.is_none());
        assert_eq!(
            db.time_entries("2026-12-13").unwrap()[0].content,
            "为长期计划投入"
        );
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn version_two_migration_preserves_time_entries() {
        let dir = std::env::temp_dir().join(format!("partner-v2-record-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("partner.sqlite3");
        let c = Connection::open(&path).unwrap();
        c.execute_batch(include_str!("../../migrations/001_initial.sql"))
            .unwrap();
        c.execute_batch(include_str!("../../migrations/002_daily_records.sql"))
            .unwrap();
        c.execute("INSERT INTO time_entries(id,record_date,starts_at,ends_at,content,source) VALUES('old','2026-12-13',100,200,'原有时间记录','manual')",[]).unwrap();
        drop(c);
        let db = Database::open(&path).unwrap();
        assert_eq!(db.version().unwrap(), 4);
        let rows = db.time_entries("2026-12-13").unwrap();
        assert_eq!(rows[0].content, "原有时间记录");
        assert!(rows[0].goal_id.is_none());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
