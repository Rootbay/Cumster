-- Initial database schema

CREATE TABLE IF NOT EXISTS clients (
    hwid TEXT PRIMARY KEY,
    info_json TEXT NOT NULL,
    last_seen DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS client_notes (
    hwid TEXT PRIMARY KEY,
    note TEXT NOT NULL,
    FOREIGN KEY(hwid) REFERENCES clients(hwid) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS pending_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hwid TEXT NOT NULL,
    task_blob BLOB NOT NULL,
    FOREIGN KEY(hwid) REFERENCES clients(hwid)
);

CREATE TABLE IF NOT EXISTS task_results (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hwid TEXT NOT NULL,
    plugin_id INTEGER NOT NULL,
    status TEXT NOT NULL,
    message TEXT,
    data BLOB,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY(hwid) REFERENCES clients(hwid)
);

CREATE TABLE IF NOT EXISTS operators (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    username TEXT UNIQUE NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL DEFAULT 'operator',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS operator_sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    operator_id INTEGER NOT NULL,
    token TEXT UNIQUE NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY(operator_id) REFERENCES operators(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS activity_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hwid TEXT,
    action TEXT NOT NULL,
    plugin_id INTEGER,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS hwid_usernames (
    hwid TEXT PRIMARY KEY,
    username TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS builds (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    target TEXT NOT NULL,
    mode TEXT NOT NULL,
    config_json TEXT NOT NULL,
    artifact_path TEXT,
    artifact_size INTEGER,
    status TEXT NOT NULL DEFAULT 'success',
    build_log TEXT DEFAULT '',
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS window_watcher_rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hwid TEXT NOT NULL,
    pattern TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS window_watcher_alerts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    hwid TEXT NOT NULL,
    window_title TEXT NOT NULL,
    matched_pattern TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY(hwid) REFERENCES clients(hwid) ON DELETE CASCADE
);

-- Performance indexes
CREATE INDEX IF NOT EXISTS idx_pending_tasks ON pending_tasks(hwid);
CREATE INDEX IF NOT EXISTS idx_task_results ON task_results(hwid);
CREATE INDEX IF NOT EXISTS idx_ww_rules_hwid ON window_watcher_rules(hwid);
CREATE INDEX IF NOT EXISTS idx_ww_alerts_hwid ON window_watcher_alerts(hwid);
CREATE INDEX IF NOT EXISTS idx_activity_log ON activity_log(created_at DESC);
