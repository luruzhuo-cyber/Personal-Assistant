use super::database::Database;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Pomodoro {
    pub phase: String,
    pub status: String,
    pub focus_minutes: i64,
    pub break_minutes: i64,
    pub remaining_seconds: i64,
    pub deadline: Option<i64>,
    pub started_at: Option<i64>,
    pub task_id: Option<String>,
    pub goal_id: Option<String>,
    pub label: String,
    pub session: String,
}
impl Default for Pomodoro {
    fn default() -> Self {
        Self {
            phase: "focus".into(),
            status: "idle".into(),
            focus_minutes: 25,
            break_minutes: 5,
            remaining_seconds: 1500,
            deadline: None,
            started_at: None,
            task_id: None,
            goal_id: None,
            label: "自由专注".into(),
            session: uuid::Uuid::new_v4().to_string(),
        }
    }
}
pub fn read(c: &Connection) -> Result<Pomodoro> {
    let value: Option<String> = c
        .query_row(
            "SELECT value_json FROM settings WHERE key='tools.pomodoro'",
            [],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    value
        .map(|v| serde_json::from_str(&v).map_err(err))
        .transpose()
        .map(|v| v.unwrap_or_default())
}
fn write(c: &Connection, p: &Pomodoro) -> Result<()> {
    c.execute("INSERT INTO settings(key,value_json) VALUES('tools.pomodoro',?1) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json",[serde_json::to_string(p).map_err(err)?]).map_err(err)?;
    Ok(())
}
fn checkpoint(c: &Connection, p: &mut Pomodoro, now: i64) -> Result<()> {
    if p.status != "running" {
        return Ok(());
    }
    let start = p.started_at.ok_or("计时状态缺少开始时间")?;
    let end = now
        .min(p.deadline.ok_or("计时状态缺少结束时间")?)
        .max(start);
    if p.phase == "focus" && end > start {
        let task = if let Some(id) = &p.task_id {
            c.query_row("SELECT id FROM tasks WHERE id=?1", [id], |r| {
                r.get::<_, String>(0)
            })
            .optional()
            .map_err(err)?
        } else {
            None
        };
        let goal = if let Some(id) = &p.goal_id {
            c.query_row("SELECT id FROM goals WHERE id=?1", [id], |r| {
                r.get::<_, String>(0)
            })
            .optional()
            .map_err(err)?
        } else {
            None
        };
        for (day, a, b) in super::daily::segments(start, end)? {
            c.execute("INSERT INTO time_entries(id,record_date,starts_at,ends_at,content,task_id,goal_id,source,session_key) VALUES(?1,?2,?3,?4,?5,?6,?7,'timer',?8) ON CONFLICT(session_key) DO NOTHING",params![uuid::Uuid::new_v4().to_string(),day,a,b,p.label,task,goal,format!("pomodoro:{}:{start}:{a}",p.session)]).map_err(err)?;
        }
        if let Some(id) = task {
            let key = format!("task_timer:{id}");
            let value: Option<String> = c
                .query_row(
                    "SELECT value_json FROM settings WHERE key=?1",
                    [&key],
                    |r| r.get(0),
                )
                .optional()
                .map_err(err)?;
            let mut timer = value
                .map(|v| serde_json::from_str::<super::capture::Timer>(&v).map_err(err))
                .transpose()?
                .unwrap_or(super::capture::Timer {
                    task_id: id,
                    elapsed_seconds: 0,
                    running_since: None,
                });
            timer.elapsed_seconds += end - start;
            timer.running_since = None;
            c.execute("INSERT INTO settings(key,value_json) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json",params![key,serde_json::to_string(&timer).map_err(err)?]).map_err(err)?;
        }
    }
    p.remaining_seconds = (p.deadline.unwrap() - end).max(0);
    p.started_at = None;
    p.deadline = None;
    p.status = if p.remaining_seconds == 0 {
        "finished"
    } else {
        "paused"
    }
    .into();
    Ok(())
}
impl Database {
    pub fn pomodoro_state(&mut self, _now: i64) -> Result<Pomodoro> {
        read(&self.connection)
    }
    pub fn pomodoro_tick(&mut self, now: i64) -> Result<Option<String>> {
        let tx = self.connection.transaction().map_err(err)?;
        let mut p = read(&tx)?;
        if p.status != "running" || p.deadline.is_none_or(|t| t > now) {
            return Ok(None);
        }
        checkpoint(&tx, &mut p, now)?;
        write(&tx, &p)?;
        tx.commit().map_err(err)?;
        Ok(Some(
            if p.phase == "focus" {
                "本轮专注已完成，休息一下吧"
            } else {
                "休息结束，可以开始下一轮专注"
            }
            .into(),
        ))
    }
    pub fn pomodoro_action(
        &mut self,
        operation: &str,
        input: Option<Pomodoro>,
        now: i64,
    ) -> Result<Pomodoro> {
        self.pomodoro_tick(now)?;
        let tx = self.connection.transaction().map_err(err)?;
        let mut p = read(&tx)?;
        match operation {
            "start" => {
                if p.status == "running" {
                    return Err("请先暂停或结束当前计时".into());
                }
                let value = input.ok_or("请设置专注时间")?;
                if !(1..=240).contains(&value.focus_minutes)
                    || !(1..=60).contains(&value.break_minutes)
                    || value.task_id.is_some() && value.goal_id.is_some()
                {
                    return Err("专注设置有误，请重新选择".into());
                }
                p = Pomodoro {
                    focus_minutes: value.focus_minutes,
                    break_minutes: value.break_minutes,
                    remaining_seconds: value.focus_minutes * 60,
                    task_id: value.task_id,
                    goal_id: value.goal_id,
                    ..Pomodoro::default()
                };
                if let Some(id) = &p.task_id {
                    p.label = tx
                        .query_row(
                            "SELECT title FROM tasks WHERE id=?1 AND status!='completed'",
                            [id],
                            |r| r.get(0),
                        )
                        .map_err(|_| "请选择未完成的任务".to_string())?;
                }
                if let Some(id) = &p.goal_id {
                    p.label = tx
                        .query_row("SELECT title FROM goals WHERE id=?1", [id], |r| r.get(0))
                        .map_err(|_| "请选择有效目标".to_string())?;
                }
            }
            "pause" => {
                checkpoint(&tx, &mut p, now)?;
            }
            "resume" => {
                if p.status != "paused" {
                    return Err("请选择已暂停的番茄钟".into());
                }
            }
            "finish" | "reset" => {
                checkpoint(&tx, &mut p, now)?;
                p.status = if operation == "reset" {
                    "idle"
                } else {
                    "finished"
                }
                .into();
                if operation == "reset" {
                    p.remaining_seconds = p.focus_minutes * 60;
                    p.phase = "focus".into();
                }
            }
            "break" => {
                if p.status == "running" {
                    return Err("请先结束本轮专注".into());
                }
                p.phase = "break".into();
                p.remaining_seconds = p.break_minutes * 60;
                p.session = uuid::Uuid::new_v4().to_string();
            }
            _ => return Err("请选择有效操作".into()),
        }
        if ["start", "resume", "break"].contains(&operation) {
            let mut stmt = tx
                .prepare("SELECT value_json FROM settings WHERE key LIKE 'task_timer:%'")
                .map_err(err)?;
            let rows = stmt.query_map([], |r| r.get::<_, String>(0)).map_err(err)?;
            let timers = rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?;
            drop(stmt);
            for value in timers {
                let timer: super::capture::Timer = serde_json::from_str(&value).map_err(err)?;
                super::capture::pause_timer(&tx, &timer.task_id, now)?;
            }
            p.status = "running".into();
            p.started_at = Some(now);
            p.deadline = Some(now + p.remaining_seconds);
        }
        write(&tx, &p)?;
        tx.commit().map_err(err)?;
        Ok(p)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durable_pause_resume_finish_without_duplicates() {
        let dir = std::env::temp_dir().join(format!("partner-pomo-{}", uuid::Uuid::new_v4()));
        let path = dir.join("data.sqlite3");
        let mut db = Database::open(&path).unwrap();
        let input = Pomodoro {
            focus_minutes: 1,
            ..Pomodoro::default()
        };
        db.pomodoro_action("start", Some(input), 1000).unwrap();
        db.pomodoro_action("pause", None, 1020).unwrap();
        assert_eq!(read(&db.connection).unwrap().remaining_seconds, 40);
        drop(db);
        let mut db = Database::open(&path).unwrap();
        db.pomodoro_action("resume", None, 1100).unwrap();
        assert!(db.pomodoro_tick(1140).unwrap().is_some());
        assert!(db.pomodoro_tick(1200).unwrap().is_none());
        let (count, seconds): (i64, i64) = db
            .connection
            .query_row(
                "SELECT count(*),sum(ends_at-starts_at) FROM time_entries",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((count, seconds), (2, 60));
        db.pomodoro_action("break", None, 1200).unwrap();
        db.pomodoro_action("finish", None, 1220).unwrap();
        assert_eq!(
            db.connection
                .query_row("SELECT count(*) FROM time_entries", [], |r| r
                    .get::<_, i64>(0))
                .unwrap(),
            2
        );
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
#[cfg(test)]
mod integration_tests {
    use super::*;
    #[test]
    fn task_timer_handoff_readonly_poll_and_completion() {
        let dir = std::env::temp_dir().join(format!("partner-pomo-task-{}", uuid::Uuid::new_v4()));
        let mut db = Database::open(&dir.join("data.sqlite3")).unwrap();
        let task = db
            .save_task(crate::storage::planning::TaskInput {
                id: None,
                goal_id: None,
                title: "任务专注".into(),
                notes: "".into(),
                planned_date: "2026-12-18".into(),
                status: "pending".into(),
            })
            .unwrap();
        db.timer_change(&task, true, 100).unwrap();
        let input = Pomodoro {
            focus_minutes: 1,
            task_id: Some(task.clone()),
            ..Pomodoro::default()
        };
        db.pomodoro_action("start", Some(input), 130).unwrap();
        assert!(db.timer_change(&task, true, 140).is_err());
        assert_eq!(db.pomodoro_state(190).unwrap().status, "running");
        assert!(db.pomodoro_tick(190).unwrap().is_some());
        assert!(db.pomodoro_tick(200).unwrap().is_none());
        assert_eq!(
            db.timers()
                .unwrap()
                .iter()
                .find(|t| t.task_id == task)
                .unwrap()
                .elapsed_seconds,
            90
        );
        let seconds: i64 = db
            .connection
            .query_row("SELECT sum(ends_at-starts_at) FROM time_entries", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(seconds, 90);
        let bad = Pomodoro {
            focus_minutes: 0,
            ..Pomodoro::default()
        };
        assert!(db.pomodoro_action("start", Some(bad), 220).is_err());
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
