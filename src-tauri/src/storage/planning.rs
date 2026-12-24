use super::database::Database;
use rusqlite::params;
use serde::{Deserialize, Serialize};
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Clone, Serialize, Deserialize)]
pub struct GoalInput {
    pub id: Option<String>,
    pub parent_id: Option<String>,
    pub title: String,
    pub description: String,
    pub period_type: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub status: String,
}
#[derive(Serialize)]
pub struct Goal {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub description: String,
    pub period_type: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub status: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct TaskInput {
    pub id: Option<String>,
    pub goal_id: Option<String>,
    pub title: String,
    pub notes: String,
    pub planned_date: String,
    pub status: String,
}
#[derive(Serialize)]
pub struct Task {
    pub id: String,
    pub goal_id: Option<String>,
    pub title: String,
    pub notes: String,
    pub planned_date: String,
    pub status: String,
    pub sort_order: f64,
    pub completed_at: Option<String>,
}
fn date(value: &str) -> Result<()> {
    if chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
        .map(|d| d.to_string() == value)
        .unwrap_or(false)
    {
        Ok(())
    } else {
        Err("请选择有效日期".into())
    }
}
fn title(value: &str) -> Result<()> {
    if value.trim().is_empty() || value.chars().count() > 200 {
        Err("标题请填写1至200字".into())
    } else {
        Ok(())
    }
}
impl Database {
    pub fn list_goals(&self) -> Result<Vec<Goal>> {
        let mut s=self.connection.prepare("SELECT id,parent_id,title,description,period_type,start_date,end_date,status FROM goals ORDER BY sort_order,created_at,id").map_err(err)?;
        let rows = s
            .query_map([], |r| {
                Ok(Goal {
                    id: r.get(0)?,
                    parent_id: r.get(1)?,
                    title: r.get(2)?,
                    description: r.get(3)?,
                    period_type: r.get(4)?,
                    start_date: r.get(5)?,
                    end_date: r.get(6)?,
                    status: r.get(7)?,
                })
            })
            .map_err(err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)
    }
    pub fn save_goal(&mut self, input: GoalInput) -> Result<String> {
        title(&input.title)?;
        if input.description.chars().count() > 100000 {
            return Err("描述最多100000字".into());
        }
        if !["year", "quarter", "custom"].contains(&input.period_type.as_str())
            || !["active", "completed", "archived"].contains(&input.status.as_str())
        {
            return Err("请选择有效目标周期和状态".into());
        }
        if let Some(d) = &input.start_date {
            date(d)?
        }
        if let Some(d) = &input.end_date {
            date(d)?
        }
        if input.start_date.is_some()
            && input.end_date.is_some()
            && input.start_date > input.end_date
        {
            return Err("结束日期应晚于或等于开始日期".into());
        }
        let id = input
            .id
            .clone()
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let tx = self.connection.transaction().map_err(err)?;
        if let Some(parent) = &input.parent_id {
            let found: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM goals WHERE id=?1)",
                    [parent],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if !found {
                return Err("父目标已删除，请重新选择".into());
            }
            let cycle:bool=tx.query_row("WITH RECURSIVE ancestors(id,parent_id) AS (SELECT id,parent_id FROM goals WHERE id=?1 UNION SELECT g.id,g.parent_id FROM goals g JOIN ancestors a ON g.id=a.parent_id) SELECT EXISTS(SELECT 1 FROM ancestors WHERE id=?2)",params![parent,id],|r|r.get(0)).map_err(err)?;
            if cycle {
                return Err("子目标不能成为自己的上级目标".into());
            }
        }
        if input.id.is_some() {
            let n=tx.execute("UPDATE goals SET parent_id=?1,title=?2,description=?3,period_type=?4,start_date=?5,end_date=?6,status=?7,updated_at=CURRENT_TIMESTAMP WHERE id=?8",params![input.parent_id,input.title.trim(),input.description,input.period_type,input.start_date,input.end_date,input.status,id]).map_err(err)?;
            if n == 0 {
                return Err("目标已删除，请重新新建".into());
            }
        } else {
            tx.execute("INSERT INTO goals(id,parent_id,title,description,period_type,start_date,end_date,status) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)",params![id,input.parent_id,input.title.trim(),input.description,input.period_type,input.start_date,input.end_date,input.status]).map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(id)
    }
    pub fn delete_goal(&mut self, id: &str) -> Result<()> {
        self.connection
            .execute("DELETE FROM goals WHERE id=?1", [id])
            .map_err(err)?;
        Ok(())
    }
    pub fn list_tasks(&self, day: &str) -> Result<Vec<Task>> {
        date(day)?;
        let mut s=self.connection.prepare("SELECT id,goal_id,title,notes,planned_date,status,sort_order,completed_at FROM tasks WHERE planned_date=?1 ORDER BY sort_order,created_at,id").map_err(err)?;
        let rows = s
            .query_map([day], |r| {
                Ok(Task {
                    id: r.get(0)?,
                    goal_id: r.get(1)?,
                    title: r.get(2)?,
                    notes: r.get(3)?,
                    planned_date: r.get(4)?,
                    status: r.get(5)?,
                    sort_order: r.get(6)?,
                    completed_at: r.get(7)?,
                })
            })
            .map_err(err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)
    }
    pub fn save_task(&mut self, input: TaskInput) -> Result<String> {
        title(&input.title)?;
        date(&input.planned_date)?;
        if input.notes.chars().count() > 100000 {
            return Err("任务备注最多100000字".into());
        }
        if !["pending", "in_progress", "completed"].contains(&input.status.as_str()) {
            return Err("请选择有效任务状态".into());
        }
        let tx = self.connection.transaction().map_err(err)?;
        if let Some(goal) = &input.goal_id {
            let exists: bool = tx
                .query_row(
                    "SELECT EXISTS(SELECT 1 FROM goals WHERE id=?1)",
                    [goal],
                    |r| r.get(0),
                )
                .map_err(err)?;
            if !exists {
                return Err("关联目标已删除，请重新选择".into());
            }
        }
        let id = input
            .id
            .clone()
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        if input.id.is_some() {
            let n=tx.execute("UPDATE tasks SET title=?1,notes=?2,planned_date=?3,status=?4,key_result_id=CASE WHEN goal_id IS ?5 THEN key_result_id ELSE NULL END,goal_id=?5,completed_at=CASE WHEN ?4='completed' THEN COALESCE(completed_at,strftime('%Y-%m-%dT%H:%M:%fZ','now')) ELSE NULL END,sort_order=CASE WHEN planned_date=?3 THEN sort_order ELSE COALESCE((SELECT MAX(sort_order)+1 FROM tasks WHERE planned_date=?3),0) END,updated_at=CURRENT_TIMESTAMP WHERE id=?6",params![input.title.trim(),input.notes,input.planned_date,input.status,input.goal_id,id]).map_err(err)?;
            if n == 0 {
                return Err("任务已删除，请重新新建".into());
            }
        } else {
            tx.execute("INSERT INTO tasks(id,title,notes,planned_date,status,goal_id,sort_order,completed_at) VALUES(?1,?2,?3,?4,?5,?6,COALESCE((SELECT MAX(sort_order)+1 FROM tasks WHERE planned_date=?4),0),CASE WHEN ?5='completed' THEN strftime('%Y-%m-%dT%H:%M:%fZ','now') ELSE NULL END)",params![id,input.title.trim(),input.notes,input.planned_date,input.status,input.goal_id]).map_err(err)?;
        }
        if input.status == "completed" {
            super::capture::pause_timer(&tx, &id, chrono::Utc::now().timestamp())?;
        }
        tx.commit().map_err(err)?;
        Ok(id)
    }
    pub fn delete_task(&mut self, id: &str) -> Result<()> {
        let tx = self.connection.transaction().map_err(err)?;
        super::capture::pause_timer(&tx, id, chrono::Utc::now().timestamp())?;
        tx.execute(
            "DELETE FROM settings WHERE key=?1",
            [format!("task_timer:{id}")],
        )
        .map_err(err)?;
        tx.execute("DELETE FROM tasks WHERE id=?1", [id])
            .map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(())
    }
    pub fn move_task(&mut self, id: &str, direction: i32) -> Result<()> {
        if direction != 1 && direction != -1 {
            return Err("请选择上移或下移".into());
        }
        let tx = self.connection.transaction().map_err(err)?;
        let day: String = tx
            .query_row("SELECT planned_date FROM tasks WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .map_err(err)?;
        let mut ids = {
            let mut s = tx
                .prepare(
                    "SELECT id FROM tasks WHERE planned_date=?1 ORDER BY sort_order,created_at,id",
                )
                .map_err(err)?;
            let rows = s.query_map([day], |r| r.get::<_, String>(0)).map_err(err)?;
            rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)?
        };
        let position = ids.iter().position(|v| v == id).ok_or("任务已删除")?;
        let target = position as i32 + direction;
        if target >= 0 && (target as usize) < ids.len() {
            ids.swap(position, target as usize);
            for (index, key) in ids.iter().enumerate() {
                tx.execute(
                    "UPDATE tasks SET sort_order=?1 WHERE id=?2",
                    params![index as i64, key],
                )
                .map_err(err)?;
            }
        }
        tx.commit().map_err(err)?;
        Ok(())
    }
}

impl Database {
    pub fn move_goal_node(
        &mut self,
        id: &str,
        parent: Option<&str>,
        before: Option<&str>,
    ) -> Result<()> {
        let tx = self.connection.transaction().map_err(err)?;
        let exists: bool = tx
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM goals WHERE id=?1)",
                [id],
                |r| r.get(0),
            )
            .map_err(err)?;
        if !exists {
            return Err("目标已删除，请刷新".into());
        }
        if let Some(p) = parent {
            let cycle:bool=tx.query_row("WITH RECURSIVE a(id,parent_id) AS (SELECT id,parent_id FROM goals WHERE id=?1 UNION SELECT g.id,g.parent_id FROM goals g JOIN a ON g.id=a.parent_id) SELECT EXISTS(SELECT 1 FROM a WHERE id=?2)",params![p,id],|r|r.get(0)).map_err(err)?;
            if cycle {
                return Err("不能移入自己的子目标".into());
            }
        }
        let mut ids: Vec<String> = {
            let mut stmt=tx.prepare("SELECT id FROM goals WHERE parent_id IS ?1 AND id!=?2 ORDER BY sort_order,created_at,id").map_err(err)?;
            let rows = stmt
                .query_map(params![parent, id], |r| r.get(0))
                .map_err(err)?;
            rows.collect::<rusqlite::Result<_>>().map_err(err)?
        };
        let at = if let Some(b) = before {
            ids.iter()
                .position(|v| v == b)
                .ok_or("目标顺序已改变，请刷新")?
        } else {
            ids.len()
        };
        ids.insert(at, id.into());
        tx.execute(
            "UPDATE goals SET parent_id=?1 WHERE id=?2",
            params![parent, id],
        )
        .map_err(err)?;
        for (i, key) in ids.iter().enumerate() {
            tx.execute(
                "UPDATE goals SET sort_order=?1 WHERE id=?2",
                params![(i as i64) * 1024, key],
            )
            .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(())
    }
}
#[cfg(test)]
mod drag_tests {
    use super::*;
    #[test]
    fn move_tree_cycle_sort_restart_and_atomic_failure() {
        let dir = std::env::temp_dir().join(format!("partner-drag-{}", uuid::Uuid::new_v4()));
        let path = dir.join("partner.sqlite3");
        let mut db = Database::open(&path).unwrap();
        let mut make = |name: &str, parent: Option<String>| {
            db.save_goal(GoalInput {
                id: None,
                parent_id: parent,
                title: name.into(),
                description: "".into(),
                period_type: "year".into(),
                start_date: None,
                end_date: None,
                status: "active".into(),
            })
            .unwrap()
        };
        let a = make("A", None);
        let b = make("B", None);
        let c = make("C", Some(a.clone()));
        let d = make("D", Some(c.clone()));
        assert!(db.move_goal_node(&a, Some(&d), None).is_err());
        assert!(db.move_goal_node(&a, Some(&a), None).is_err());
        db.move_goal_node(&b, Some(&c), Some(&d)).unwrap();
        let nodes = db.list_goals().unwrap();
        assert_eq!(
            nodes
                .iter()
                .find(|g| g.id == b)
                .unwrap()
                .parent_id
                .as_deref(),
            Some(c.as_str())
        );
        let children: Vec<_> = nodes
            .iter()
            .filter(|g| g.parent_id.as_deref() == Some(c.as_str()))
            .map(|g| g.id.clone())
            .collect();
        assert_eq!(children, vec![b.clone(), d.clone()]);
        db.connection.execute_batch("CREATE TRIGGER fail_move BEFORE UPDATE OF sort_order ON goals BEGIN SELECT RAISE(ABORT,'模拟失败'); END;").unwrap();
        assert!(db.move_goal_node(&b, None, Some(&a)).is_err());
        assert_eq!(
            db.list_goals()
                .unwrap()
                .iter()
                .find(|g| g.id == b)
                .unwrap()
                .parent_id
                .as_deref(),
            Some(c.as_str())
        );
        db.connection
            .execute_batch("DROP TRIGGER fail_move;")
            .unwrap();
        db.move_goal_node(&b, None, Some(&a)).unwrap();
        drop(db);
        let db = Database::open(&path).unwrap();
        let roots: Vec<_> = db
            .list_goals()
            .unwrap()
            .into_iter()
            .filter(|g| g.parent_id.is_none())
            .map(|g| g.id)
            .collect();
        assert_eq!(roots, vec![b, a]);
        drop(db);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
