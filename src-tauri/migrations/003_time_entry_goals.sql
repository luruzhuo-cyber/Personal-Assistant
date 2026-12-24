ALTER TABLE time_entries ADD COLUMN goal_id TEXT REFERENCES goals(id) ON DELETE SET NULL;
CREATE INDEX time_entry_goal ON time_entries(goal_id);
INSERT INTO schema_migrations(version) VALUES(3);
PRAGMA user_version=3;
