CREATE TABLE daily_reviews(id TEXT PRIMARY KEY,review_date TEXT NOT NULL UNIQUE,score INTEGER CHECK(score BETWEEN 1 AND 10),summary TEXT NOT NULL DEFAULT '',created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE activity_categories(id TEXT PRIMARY KEY,name TEXT NOT NULL UNIQUE,color TEXT NOT NULL);
INSERT INTO activity_categories VALUES('work','工作','#BCDC9E'),('study','学习','#A8C5DB'),('life','生活','#D4C49E'),('exercise','运动','#A4CDB8'),('rest','休息','#BDB0CF');
CREATE TABLE time_entries(id TEXT PRIMARY KEY,record_date TEXT NOT NULL,starts_at INTEGER NOT NULL,ends_at INTEGER NOT NULL CHECK(ends_at>starts_at),content TEXT NOT NULL CHECK(length(trim(content))>0),task_id TEXT REFERENCES tasks(id) ON DELETE SET NULL,category_id TEXT REFERENCES activity_categories(id) ON DELETE SET NULL,source TEXT NOT NULL CHECK(source IN ('manual','timer')),session_key TEXT UNIQUE,created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE INDEX time_entries_date ON time_entries(record_date,starts_at);
INSERT INTO schema_migrations(version) VALUES(2);
PRAGMA user_version=2;
