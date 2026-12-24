use super::database::Database;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::{Deserialize, Serialize};
type Result<T> = std::result::Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Timer {
    pub task_id: String,
    pub elapsed_seconds: i64,
    pub running_since: Option<i64>,
}
#[derive(Serialize)]
pub struct Idea {
    pub category_id: Option<String>,
    pub id: String,
    pub content: String,
    pub source_url: Option<String>,
    pub status: String,
    pub created_at: String,
    pub converted_task_id: Option<String>,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct IdeaCategory {
    pub id: String,
    pub name: String,
}
#[derive(Default, Serialize, Deserialize)]
struct Taxonomy {
    categories: Vec<IdeaCategory>,
    assignments: std::collections::HashMap<String, String>,
}
fn taxonomy(c: &rusqlite::Connection) -> Result<Taxonomy> {
    let value: Option<String> = c
        .query_row(
            "SELECT value_json FROM settings WHERE key='idea_taxonomy'",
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
fn write_taxonomy(c: &rusqlite::Connection, value: &Taxonomy) -> Result<()> {
    c.execute("INSERT INTO settings(key,value_json) VALUES('idea_taxonomy',?1) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json",[serde_json::to_string(value).map_err(err)?]).map_err(err)?;
    Ok(())
}
pub fn pause_timer(tx: &Transaction, id: &str, now: i64) -> Result<()> {
    let key = format!("task_timer:{id}");
    let value: Option<String> = tx
        .query_row(
            "SELECT value_json FROM settings WHERE key=?1",
            [&key],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(value) = value {
        let mut timer: Timer = serde_json::from_str(&value).map_err(err)?;
        if let Some(start) = timer.running_since.take() {
            super::daily::record_timer(tx, id, start, now)?;
            timer.elapsed_seconds += now.saturating_sub(start).max(0);
            tx.execute(
                "UPDATE settings SET value_json=?1 WHERE key=?2",
                params![serde_json::to_string(&timer).map_err(err)?, key],
            )
            .map_err(err)?;
        }
    }
    Ok(())
}
impl Database {
    pub fn timers(&self) -> Result<Vec<Timer>> {
        let mut s = self
            .connection
            .prepare("SELECT value_json FROM settings WHERE key LIKE 'task_timer:%'")
            .map_err(err)?;
        let rows = s.query_map([], |r| r.get::<_, String>(0)).map_err(err)?;
        rows.map(|row| serde_json::from_str(&row.map_err(err)?).map_err(err))
            .collect()
    }
    pub fn timer_change(&mut self, id: &str, running: bool, now: i64) -> Result<Timer> {
        self.pomodoro_tick(now)?;
        if running && super::pomodoro::read(&self.connection)?.status == "running" {
            return Err("请先暂停番茄钟，再开始普通计时".into());
        }
        let tx = self.connection.transaction().map_err(err)?;
        let status: String = tx
            .query_row("SELECT status FROM tasks WHERE id=?1", [id], |r| r.get(0))
            .map_err(err)?;
        if running && status == "completed" {
            return Err("请先将任务恢复为未完成，再开始计时".into());
        }
        let timers: Vec<Timer> = {
            let mut s = tx
                .prepare("SELECT value_json FROM settings WHERE key LIKE 'task_timer:%'")
                .map_err(err)?;
            let rows = s.query_map([], |r| r.get::<_, String>(0)).map_err(err)?;
            rows.map(|row| serde_json::from_str(&row.map_err(err)?).map_err(err))
                .collect::<Result<_>>()?
        };
        for timer in &timers {
            if timer.task_id == id || running {
                pause_timer(&tx, &timer.task_id, now)?;
            }
        }
        let key = format!("task_timer:{id}");
        let value: Option<String> = tx
            .query_row(
                "SELECT value_json FROM settings WHERE key=?1",
                [&key],
                |r| r.get(0),
            )
            .optional()
            .map_err(err)?;
        let mut timer = value
            .map(|v| serde_json::from_str::<Timer>(&v).map_err(err))
            .transpose()?
            .unwrap_or(Timer {
                task_id: id.into(),
                elapsed_seconds: 0,
                running_since: None,
            });
        timer.running_since = if running { Some(now) } else { None };
        tx.execute("INSERT INTO settings(key,value_json) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value_json=excluded.value_json",params![key,serde_json::to_string(&timer).map_err(err)?]).map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(timer)
    }
    pub fn list_idea_categories(&self) -> Result<Vec<IdeaCategory>> {
        Ok(taxonomy(&self.connection)?.categories)
    }
    pub fn create_idea_category(&mut self, name: &str) -> Result<IdeaCategory> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 24 {
            return Err("分类名称请填写1至24个字".into());
        }
        let tx = self.connection.transaction().map_err(err)?;
        let mut data = taxonomy(&tx)?;
        if data
            .categories
            .iter()
            .any(|c| c.name.to_lowercase() == name.to_lowercase())
        {
            return Err("已有同名分类，请直接选择".into());
        }
        if data.categories.len() >= 50 {
            return Err("最多保留50个分类，请删除一个分类后再添加".into());
        }
        let category = IdeaCategory {
            id: uuid::Uuid::new_v4().to_string(),
            name: name.into(),
        };
        data.categories.push(category.clone());
        write_taxonomy(&tx, &data)?;
        tx.commit().map_err(err)?;
        Ok(category)
    }
    pub fn assign_idea_category(&mut self, id: &str, category_id: Option<&str>) -> Result<()> {
        let tx = self.connection.transaction().map_err(err)?;
        let mut data = taxonomy(&tx)?;
        if let Some(category_id) = category_id {
            if !data.categories.iter().any(|c| c.id == category_id) {
                return Err("分类已删除，请重新选择".into());
            }
            data.assignments.insert(id.into(), category_id.into());
        } else {
            data.assignments.remove(id);
        }
        let n = tx
            .execute(
                "UPDATE ideas SET status=?1,updated_at=CURRENT_TIMESTAMP WHERE id=?2",
                params![
                    if category_id.is_some() {
                        "archived"
                    } else {
                        "inbox"
                    },
                    id
                ],
            )
            .map_err(err)?;
        if n == 0 {
            return Err("灵感已删除，请刷新列表".into());
        }
        write_taxonomy(&tx, &data)?;
        tx.commit().map_err(err)?;
        Ok(())
    }
    pub fn delete_idea_category(&mut self, id: &str) -> Result<()> {
        let tx = self.connection.transaction().map_err(err)?;
        let mut data = taxonomy(&tx)?;
        data.categories.retain(|c| c.id != id);
        for (idea, category) in &data.assignments {
            if category == id {
                tx.execute(
                    "UPDATE ideas SET status='inbox' WHERE id=?1 AND status='archived'",
                    [idea],
                )
                .map_err(err)?;
            }
        }
        data.assignments.retain(|_, c| c != id);
        write_taxonomy(&tx, &data)?;
        tx.commit().map_err(err)?;
        Ok(())
    }
    pub fn list_ideas(&self, status: &str) -> Result<Vec<Idea>> {
        if !["all", "inbox", "archived", "converted"].contains(&status) {
            return Err("请选择有效分类".into());
        }
        let data = taxonomy(&self.connection)?;
        let mut s=self.connection.prepare("SELECT id,content,source_url,status,created_at,converted_task_id FROM ideas WHERE (?1='all' OR status=?1) ORDER BY created_at DESC,id DESC").map_err(err)?;
        let rows = s
            .query_map([status], |r| {
                Ok(Idea {
                    category_id: data.assignments.get(&r.get::<_, String>(0)?).cloned(),
                    id: r.get(0)?,
                    content: r.get(1)?,
                    source_url: r.get(2)?,
                    status: r.get(3)?,
                    created_at: r.get(4)?,
                    converted_task_id: r.get(5)?,
                })
            })
            .map_err(err)?;
        rows.collect::<rusqlite::Result<Vec<_>>>().map_err(err)
    }
    pub fn save_idea(
        &mut self,
        id: Option<&str>,
        content: &str,
        url: Option<&str>,
    ) -> Result<String> {
        if content.trim().is_empty() || content.chars().count() > 100000 {
            return Err("请填写1至100000字的灵感内容".into());
        }
        let url = url.filter(|v| !v.trim().is_empty());
        if let Some(url) = url {
            if url.len() > 4096 || !(url.starts_with("https://") || url.starts_with("http://")) {
                return Err("链接请使用 http:// 或 https:// 开头".into());
            }
        }
        let key = id
            .map(str::to_owned)
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let tx = self.connection.transaction().map_err(err)?;
        if id.is_some() {
            let n=tx.execute("UPDATE ideas SET content=?1,source_url=?2,updated_at=CURRENT_TIMESTAMP WHERE id=?3",params![content.trim(),url,key]).map_err(err)?;
            if n == 0 {
                return Err("灵感已删除，请另存为新记录".into());
            }
        } else {
            tx.execute(
                "INSERT INTO ideas(id,content,source_url) VALUES(?1,?2,?3)",
                params![key, content.trim(), url],
            )
            .map_err(err)?;
            tx.execute("DELETE FROM drafts WHERE module='ideas'", [])
                .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        Ok(key)
    }
    pub fn set_idea_status(&mut self, id: &str, status: &str) -> Result<()> {
        if !["inbox", "archived"].contains(&status) {
            return Err("请选择收件箱或归档".into());
        }
        let n = self
            .connection
            .execute(
                "UPDATE ideas SET status=?1,updated_at=CURRENT_TIMESTAMP WHERE id=?2",
                params![status, id],
            )
            .map_err(err)?;
        if n == 0 {
            return Err("灵感已删除，请刷新列表".into());
        }
        Ok(())
    }
    pub fn delete_idea(&mut self, id: &str) -> Result<()> {
        let tx = self.connection.transaction().map_err(err)?;
        tx.execute("DELETE FROM ideas WHERE id=?1", [id])
            .map_err(err)?;
        let mut data = taxonomy(&tx)?;
        data.assignments.remove(id);
        write_taxonomy(&tx, &data)?;
        tx.commit().map_err(err)?;
        Ok(())
    }

    pub fn convert_idea(
        &mut self,
        id: &str,
        target: &str,
        day: &str,
        overwrite: bool,
    ) -> Result<String> {
        if !["task", "knowledge"].contains(&target) {
            return Err("请选择任务或知识草稿".into());
        }
        if chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d")
            .map(|d| d.to_string() != day)
            .unwrap_or(true)
        {
            return Err("请选择有效日期".into());
        }
        let tx = self.connection.transaction().map_err(err)?;
        let (content, url): (String, Option<String>) = tx
            .query_row(
                "SELECT content,source_url FROM ideas WHERE id=?1",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(err)?;
        let title: String = content
            .lines()
            .next()
            .unwrap_or(&content)
            .chars()
            .take(100)
            .collect();
        let notes = if let Some(url) = url {
            format!("{content}\n来源：{url}")
        } else {
            content.clone()
        };
        let key = uuid::Uuid::new_v4().to_string();
        if target == "task" {
            tx.execute("INSERT INTO tasks(id,title,notes,planned_date,sort_order) VALUES(?1,?2,?3,?4,COALESCE((SELECT MAX(sort_order)+1 FROM tasks WHERE planned_date=?4),0))",params![key,title,notes,day]).map_err(err)?;
        } else {
            let exists:bool=tx.query_row("SELECT EXISTS(SELECT 1 FROM drafts WHERE module='knowledge' AND (length(title)>0 OR length(content)>0))",[],|r|r.get(0)).map_err(err)?;
            if exists && !overwrite {
                return Err("已有知识草稿，请先保存，或明确选择替换草稿".into());
            }
            tx.execute("INSERT INTO drafts(module,title,content) VALUES('knowledge',?1,?2) ON CONFLICT(module) DO UPDATE SET title=excluded.title,content=excluded.content,updated_at=CURRENT_TIMESTAMP",params![title,notes]).map_err(err)?;
        }
        tx.execute("UPDATE ideas SET status='converted',converted_task_id=?1,updated_at=CURRENT_TIMESTAMP WHERE id=?2",params![if target=="task"{Some(key.clone())}else{None},id]).map_err(err)?;
        tx.commit().map_err(err)?;
        Ok(if target == "task" {
            key
        } else {
            "knowledge".into()
        })
    }
}
