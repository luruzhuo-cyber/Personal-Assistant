use super::database::Database;
use crate::Settings;
use std::path::PathBuf;
fn folder() -> PathBuf {
    let p = std::env::temp_dir().join(format!("partner-test-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&p).unwrap();
    p
}
#[test]
fn migration_reopen_and_draft() {
    let dir = folder();
    {
        let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
        db.save_draft("ideas", "title", "remember this").unwrap();
    }
    let db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    assert_eq!(
        db.get_draft("ideas").unwrap().unwrap().content,
        "remember this"
    );
    assert_eq!(db.version().unwrap(), 4);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn invalid_input_keeps_saved_draft() {
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    db.save_draft("knowledge", "a", "safe").unwrap();
    assert!(db.save_draft("unknown", "a", "lost").is_err());
    assert!(db
        .save_draft("knowledge", "a", &"x".repeat(100001))
        .is_err());
    assert_eq!(db.get_draft("knowledge").unwrap().unwrap().content, "safe");
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn backup_restore_and_invalid_backup() {
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    db.save_settings(&Settings::default()).unwrap();
    db.save_draft("ideas", "a", "original").unwrap();
    let file = db.backup(&dir).unwrap();
    db.save_draft("ideas", "b", "changed").unwrap();
    db.restore(&dir, &file).unwrap();
    assert_eq!(db.get_draft("ideas").unwrap().unwrap().content, "original");
    std::fs::write(dir.join("bad.sqlite3"), b"not sqlite").unwrap();
    assert!(db.restore(&dir, "bad.sqlite3").is_err());
    assert_eq!(db.get_draft("ideas").unwrap().unwrap().content, "original");
    assert!(db.restore(&dir, "../partner.sqlite3").is_err());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn legacy_settings_import_once() {
    let dir = folder();
    let path = dir.join("settings.json");
    std::fs::write(
        &path,
        r#"{"shortcut":"Control+Alt+P","edge_enabled":false}"#,
    )
    .unwrap();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    assert_eq!(
        db.load_or_import_settings(Some(&path)).unwrap().shortcut,
        "Control+Alt+P"
    );
    db.save_settings(&Settings::default()).unwrap();
    assert!(
        db.load_or_import_settings(Some(&path))
            .unwrap()
            .edge_enabled
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn settings_and_all_module_drafts_roundtrip() {
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let mut db = Database::open(&path).unwrap();
    db.save_settings(&Settings {
        shortcut: "Control+Alt+P".into(),
        edge_enabled: false,
    })
    .unwrap();
    for module in ["goals", "tasks", "ideas", "knowledge"] {
        db.save_draft(module, module, &format!("草稿-{module}"))
            .unwrap();
    }
    let backup = db.backup(&dir).unwrap();
    assert_eq!(
        Database::backup_settings(&dir, &backup).unwrap().shortcut,
        "Control+Alt+P"
    );
    db.save_settings(&Settings::default()).unwrap();
    db.restore(&dir, &backup).unwrap();
    drop(db);
    let mut db = Database::open(&path).unwrap();
    assert!(!db.load_or_import_settings(None).unwrap().edge_enabled);
    for module in ["goals", "tasks", "ideas", "knowledge"] {
        assert_eq!(
            db.get_draft(module).unwrap().unwrap().content,
            format!("草稿-{module}")
        );
    }
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn newer_version_backup_is_rejected_without_changing_data() {
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    db.save_settings(&Settings::default()).unwrap();
    db.save_draft("ideas", "safe", "safe").unwrap();
    let name = db.backup(&dir).unwrap();
    let source = rusqlite::Connection::open(dir.join(&name)).unwrap();
    source.execute_batch("PRAGMA user_version=5;").unwrap();
    drop(source);
    assert!(db.restore(&dir, &name).is_err());
    assert_eq!(db.get_draft("ideas").unwrap().unwrap().content, "safe");
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn malformed_legacy_settings_remain_available_for_repair() {
    let dir = folder();
    let path = dir.join("settings.json");
    std::fs::write(&path, b"broken").unwrap();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    assert!(db.load_or_import_settings(Some(&path)).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"broken");
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn backup_recovers_modified_and_deleted_knowledge_records() {
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let backups = dir.join("backups");
    let mut db = Database::open(&path).unwrap();
    db.save_settings(&Settings::default()).unwrap();
    let client = rusqlite::Connection::open(&path).unwrap();
    client.execute("INSERT INTO knowledge_entries(id,title,content,record_date) VALUES('k1','原始标题','原始内容','2026-12-11')",[]).unwrap();
    let snapshot = db.backup(&backups).unwrap();
    client
        .execute(
            "UPDATE knowledge_entries SET content='修改后内容' WHERE id='k1'",
            [],
        )
        .unwrap();
    let modified: String = client
        .query_row(
            "SELECT content FROM knowledge_entries WHERE id='k1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(modified, "修改后内容");
    db.restore(&backups, &snapshot).unwrap();
    let restored: String = client
        .query_row(
            "SELECT content FROM knowledge_entries WHERE id='k1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(restored, "原始内容");
    client
        .execute("DELETE FROM knowledge_entries WHERE id='k1'", [])
        .unwrap();
    let count: i64 = client
        .query_row("SELECT count(*) FROM knowledge_entries", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    let safety = db.restore(&backups, &snapshot).unwrap();
    let title: String = client
        .query_row(
            "SELECT title FROM knowledge_entries WHERE id='k1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(title, "原始标题");
    // The automatic safety backup permits undoing the restore itself.
    db.restore(&backups, &safety).unwrap();
    let count: i64 = client
        .query_row("SELECT count(*) FROM knowledge_entries", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    drop(client);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn backup_restores_after_database_file_is_lost() {
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let backups = dir.join("backups");
    let mut db = Database::open(&path).unwrap();
    db.save_settings(&Settings::default()).unwrap();
    db.save_draft("knowledge", "保留标题", "保留内容").unwrap();
    let snapshot = db.backup(&backups).unwrap();
    drop(db);
    // Delete only this test's own database, never any user files.
    std::fs::remove_file(&path).unwrap();
    let mut replacement = Database::open(&path).unwrap();
    assert!(replacement.get_draft("knowledge").unwrap().is_none());
    replacement.restore(&backups, &snapshot).unwrap();
    assert_eq!(
        replacement.get_draft("knowledge").unwrap().unwrap().content,
        "保留内容"
    );
    drop(replacement);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn selective_restore_preserves_new_records_and_handles_conflicts() {
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let mut db = Database::open(&path).unwrap();
    db.save_settings(&Settings::default()).unwrap();
    let c = rusqlite::Connection::open(&path).unwrap();
    c.execute("INSERT INTO knowledge_entries(id,title,content,record_date) VALUES('old','旧记录','旧内容','2026-12-11')",[]).unwrap();
    let file = db.backup(&dir).unwrap();
    c.execute("DELETE FROM knowledge_entries WHERE id='old'", [])
        .unwrap();
    c.execute("INSERT INTO knowledge_entries(id,title,content,record_date) VALUES('new','新记录','新内容','2026-12-12')",[]).unwrap();
    assert_eq!(
        db.backup_records(&dir, &file, "knowledge_entries")
            .unwrap()
            .len(),
        1
    );
    db.restore_record(&dir, &file, "knowledge_entries", "old", "keep")
        .unwrap();
    assert_eq!(
        c.query_row("SELECT count(*) FROM knowledge_entries", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        2
    );
    assert!(db
        .restore_record(&dir, &file, "knowledge_entries", "old", "keep")
        .is_err());
    db.restore_record(&dir, &file, "knowledge_entries", "old", "copy")
        .unwrap();
    assert_eq!(
        c.query_row("SELECT count(*) FROM knowledge_entries", [], |r| r
            .get::<_, i64>(0))
            .unwrap(),
        3
    );
    assert_eq!(
        c.query_row(
            "SELECT content FROM knowledge_entries WHERE id='new'",
            [],
            |r| r.get::<_, String>(0)
        )
        .unwrap(),
        "新内容"
    );
    assert!(db.backup_records(&dir, &file, "settings").is_err());
    drop(c);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn knowledge_crud_and_daily_reminder() {
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    assert!(db.save_knowledge(None, "", "正文", "2026-12-11").is_err());
    assert!(db
        .save_knowledge(None, "标题", "正文", "2026-02-30")
        .is_err());
    let id = db
        .save_knowledge(None, "标题", "正文", "2026-12-11")
        .unwrap();
    db.save_knowledge(Some(&id), "修改标题", "修改正文", "2026-12-11")
        .unwrap();
    assert_eq!(
        db.list_knowledge(Some("2026-12-11")).unwrap()[0].title,
        "修改标题"
    );
    db.set_reminder(true, "21:30").unwrap();
    let now = chrono::DateTime::parse_from_rfc3339("2026-12-11T22:00:00+08:00").unwrap();
    assert!(!db.claim_reminder(&now).unwrap());
    db.delete_knowledge(&id).unwrap();
    assert!(db.list_knowledge(None).unwrap().is_empty());
    assert!(db.claim_reminder(&now).unwrap());
    assert!(!db.claim_reminder(&now).unwrap());
    assert!(db.set_reminder(true, "25:00").is_err());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn reminder_time_resume_and_cross_day() {
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let mut db = Database::open(&path).unwrap();
    db.set_reminder(true, "21:30").unwrap();
    let before = chrono::DateTime::parse_from_rfc3339("2026-12-11T21:29:00+08:00").unwrap();
    assert!(!db.claim_reminder(&before).unwrap());
    let after = chrono::DateTime::parse_from_rfc3339("2026-12-11T22:00:00+08:00").unwrap();
    assert!(db.claim_reminder(&after).unwrap());
    drop(db);
    let mut db = Database::open(&path).unwrap();
    assert!(!db.claim_reminder(&after).unwrap());
    let c = rusqlite::Connection::open(&path).unwrap();
    c.execute(
        "UPDATE reminders SET next_fire_at='2026-12-12T00:05:00+08:00'",
        [],
    )
    .unwrap();
    let snooze = chrono::DateTime::parse_from_rfc3339("2026-12-12T00:06:00+08:00").unwrap();
    assert!(db.claim_reminder(&snooze).unwrap());
    assert!(db.get_reminder().unwrap().next_fire_at.is_none());
    let next_before = chrono::DateTime::parse_from_rfc3339("2026-12-13T08:00:00+08:00").unwrap();
    assert!(!db.claim_reminder(&next_before).unwrap());
    db.set_reminder(false, "21:30").unwrap();
    let late = chrono::DateTime::parse_from_rfc3339("2026-12-13T22:00:00+08:00").unwrap();
    assert!(!db.claim_reminder(&late).unwrap());
    drop(c);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn planning_tree_and_tasks_lifecycle() {
    use crate::storage::planning::{GoalInput, TaskInput};
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    let goal = |id: Option<String>, parent: Option<String>, title: &str| GoalInput {
        id,
        parent_id: parent,
        title: title.into(),
        description: "".into(),
        period_type: "year".into(),
        start_date: None,
        end_date: None,
        status: "active".into(),
    };
    let root = db.save_goal(goal(None, None, "年度目标")).unwrap();
    let child = db
        .save_goal(goal(None, Some(root.clone()), "子目标"))
        .unwrap();
    assert!(db
        .save_goal(goal(Some(root.clone()), Some(child.clone()), "循环"))
        .is_err());
    let task = |id: Option<String>, title: &str, status: &str| TaskInput {
        id,
        goal_id: Some(child.clone()),
        title: title.into(),
        notes: "说明".into(),
        planned_date: "2026-12-11".into(),
        status: status.into(),
    };
    let a = db.save_task(task(None, "任务A", "pending")).unwrap();
    let b = db.save_task(task(None, "任务B", "pending")).unwrap();
    db.move_task(&b, -1).unwrap();
    assert_eq!(db.list_tasks("2026-12-11").unwrap()[0].id, b);
    db.save_task(task(Some(a.clone()), "任务A修改", "completed"))
        .unwrap();
    assert!(db
        .list_tasks("2026-12-11")
        .unwrap()
        .iter()
        .find(|t| t.id == a)
        .unwrap()
        .completed_at
        .is_some());
    db.delete_goal(&child).unwrap();
    assert!(db
        .list_tasks("2026-12-11")
        .unwrap()
        .iter()
        .all(|t| t.goal_id.is_none()));
    db.delete_task(&a).unwrap();
    assert_eq!(db.list_tasks("2026-12-11").unwrap().len(), 1);
    drop(db);
    let db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    assert_eq!(db.list_tasks("2026-12-11").unwrap()[0].id, b);
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn task_dates_validation_and_carryover() {
    use crate::storage::planning::{GoalInput, TaskInput};
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    let goal = db
        .save_goal(GoalInput {
            id: None,
            parent_id: None,
            title: "目标".into(),
            description: "".into(),
            period_type: "quarter".into(),
            start_date: None,
            end_date: None,
            status: "active".into(),
        })
        .unwrap();
    let mut input = TaskInput {
        id: None,
        goal_id: Some(goal),
        title: "昨天未完成任务".into(),
        notes: "".into(),
        planned_date: "2026-12-10".into(),
        status: "pending".into(),
    };
    let id = db.save_task(input.clone()).unwrap();
    input.id = Some(id.clone());
    input.planned_date = "2026-12-11".into();
    input.status = "completed".into();
    db.save_task(input.clone()).unwrap();
    assert!(db.list_tasks("2026-12-10").unwrap().is_empty());
    assert!(db.list_tasks("2026-12-11").unwrap()[0]
        .completed_at
        .is_some());
    input.status = "pending".into();
    db.save_task(input.clone()).unwrap();
    assert!(db.list_tasks("2026-12-11").unwrap()[0]
        .completed_at
        .is_none());
    input.goal_id = Some("missing".into());
    assert!(db.save_task(input.clone()).is_err());
    assert_eq!(
        db.list_tasks("2026-12-11").unwrap()[0].title,
        "昨天未完成任务"
    );
    input.goal_id = None;
    input.planned_date = "2026-02-30".into();
    assert!(db.save_task(input).is_err());
    assert_eq!(db.list_tasks("2026-12-11").unwrap().len(), 1);
    assert!(db.move_task(&id, 0).is_err());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn task_timer_and_idea_conversion() {
    use crate::storage::planning::TaskInput;
    let dir = folder();
    let mut db = Database::open(&dir.join("partner.sqlite3")).unwrap();
    let task = db
        .save_task(TaskInput {
            id: None,
            goal_id: None,
            title: "计时任务".into(),
            notes: "".into(),
            planned_date: "2026-12-13".into(),
            status: "pending".into(),
        })
        .unwrap();
    assert_eq!(
        db.timer_change(&task, true, 100).unwrap().elapsed_seconds,
        0
    );
    assert_eq!(
        db.timer_change(&task, false, 160).unwrap().elapsed_seconds,
        60
    );
    assert_eq!(
        db.timer_change(&task, true, 200).unwrap().elapsed_seconds,
        60
    );
    assert_eq!(
        db.timer_change(&task, false, 230).unwrap().elapsed_seconds,
        90
    );
    let idea = db
        .save_idea(None, "测试灵感", Some("https://example.com"))
        .unwrap();
    let result = db.convert_idea(&idea, "task", "2026-12-13", false).unwrap();
    assert!(db
        .list_tasks("2026-12-13")
        .unwrap()
        .iter()
        .any(|t| t.id == result));
    assert_ne!(
        result,
        db.convert_idea(&idea, "task", "2026-12-13", false).unwrap()
    );
    let next = db.save_idea(None, "知识想法", None).unwrap();
    db.save_draft("knowledge", "原草稿", "保留内容").unwrap();
    assert!(db
        .convert_idea(&next, "knowledge", "2026-12-13", false)
        .is_err());
    db.convert_idea(&next, "knowledge", "2026-12-13", true)
        .unwrap();
    assert_eq!(
        db.get_draft("knowledge").unwrap().unwrap().content,
        "知识想法"
    );
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn timer_exclusive_restart_completion_and_delete() {
    use crate::storage::planning::TaskInput;
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let mut db = Database::open(&path).unwrap();
    let task = |title: &str| TaskInput {
        id: None,
        goal_id: None,
        title: title.into(),
        notes: "".into(),
        planned_date: "2026-12-13".into(),
        status: "pending".into(),
    };
    let a = db.save_task(task("A")).unwrap();
    let b = db.save_task(task("B")).unwrap();
    db.timer_change(&a, true, 100).unwrap();
    db.timer_change(&b, true, 130).unwrap();
    let timers = db.timers().unwrap();
    assert_eq!(
        timers.iter().filter(|t| t.running_since.is_some()).count(),
        1
    );
    assert_eq!(
        timers
            .iter()
            .find(|t| t.task_id == a)
            .unwrap()
            .elapsed_seconds,
        30
    );
    drop(db);
    let mut db = Database::open(&path).unwrap();
    assert_eq!(
        db.timers()
            .unwrap()
            .iter()
            .find(|t| t.task_id == b)
            .unwrap()
            .running_since,
        Some(130)
    );
    let mut input = task("B");
    input.id = Some(b.clone());
    input.status = "completed".into();
    db.save_task(input).unwrap();
    assert!(db
        .timers()
        .unwrap()
        .iter()
        .find(|t| t.task_id == b)
        .unwrap()
        .running_since
        .is_none());
    assert!(db.timer_change(&b, true, 140).is_err());
    db.delete_task(&b).unwrap();
    assert!(db.timers().unwrap().iter().all(|t| t.task_id != b));
    let idea = db.save_idea(None, "可归档灵感", None).unwrap();
    db.set_idea_status(&idea, "archived").unwrap();
    assert_eq!(db.list_ideas("archived").unwrap().len(), 1);
    db.set_idea_status(&idea, "inbox").unwrap();
    assert_eq!(db.list_ideas("inbox").unwrap().len(), 1);
    db.save_idea(Some(&idea), "更新内容", None).unwrap();
    assert_eq!(db.list_ideas("inbox").unwrap()[0].content, "更新内容");
    db.delete_idea(&idea).unwrap();
    assert!(db.list_ideas("all").unwrap().is_empty());
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn idea_categories_limits_persistence_and_converted_menu_actions() {
    let dir = folder();
    let path = dir.join("partner.sqlite3");
    let mut db = Database::open(&path).unwrap();
    let idea = db.save_idea(None, "分类测试", None).unwrap();
    assert!(db.create_idea_category(" ").is_err());
    let cat = db.create_idea_category("工作").unwrap();
    assert!(db.create_idea_category(" 工作 ").is_err());
    db.assign_idea_category(&idea, Some(&cat.id)).unwrap();
    assert_eq!(
        db.list_ideas("archived").unwrap()[0].category_id.as_deref(),
        Some(cat.id.as_str())
    );
    let a = db.convert_idea(&idea, "task", "2026-12-13", false).unwrap();
    let b = db.convert_idea(&idea, "task", "2026-12-13", false).unwrap();
    assert_ne!(a, b);
    db.assign_idea_category(&idea, Some(&cat.id)).unwrap();
    for n in 1..50 {
        db.create_idea_category(&format!("分类{n}")).unwrap();
    }
    assert!(db.create_idea_category("第51个").is_err());
    drop(db);
    let mut db = Database::open(&path).unwrap();
    assert_eq!(db.list_idea_categories().unwrap().len(), 50);
    assert_eq!(
        db.list_ideas("archived").unwrap()[0].category_id.as_deref(),
        Some(cat.id.as_str())
    );
    let backup = db.backup(&dir).unwrap();
    db.delete_idea_category(&cat.id).unwrap();
    assert_eq!(db.list_ideas("inbox").unwrap().len(), 1);
    db.restore(&dir, &backup).unwrap();
    assert_eq!(db.list_idea_categories().unwrap().len(), 50);
    assert_eq!(
        db.list_ideas("archived").unwrap()[0].category_id.as_deref(),
        Some(cat.id.as_str())
    );
    db.delete_idea_category(&cat.id).unwrap();
    db.create_idea_category("新分类").unwrap();
    assert!(db.assign_idea_category(&idea, Some("missing")).is_err());
    db.delete_idea(&idea).unwrap();
    drop(db);
    std::fs::remove_dir_all(dir).unwrap();
}
