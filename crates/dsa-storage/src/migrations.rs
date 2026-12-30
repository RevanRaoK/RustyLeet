//! SQLite open helpers and versioned schema migrations.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow};
use rusqlite::Connection;

pub const SCHEMA_VERSION: i64 = 1;

const V1_SCHEMA: &str = "
CREATE TABLE lesson_progress (
    chapter_slug TEXT PRIMARY KEY,
    scroll_pct REAL NOT NULL DEFAULT 0,
    completed_at INTEGER,
    last_section_id TEXT
);
CREATE TABLE sheet_status (
    problem_id INTEGER PRIMARY KEY,
    solved INTEGER NOT NULL DEFAULT 0,
    solved_at INTEGER,
    attempts INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE solve_twice_queue (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    problem_id INTEGER NOT NULL,
    interval_days INTEGER NOT NULL CHECK(interval_days IN (3,14)),
    due_at INTEGER NOT NULL,
    completed_at INTEGER
);
CREATE TABLE mistake_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    chapter_slug TEXT,
    problem_id TEXT,
    tag TEXT NOT NULL,
    note TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    resolved_at INTEGER
);
CREATE TABLE activity_log (
    date_iso TEXT PRIMARY KEY,
    count INTEGER NOT NULL DEFAULT 0 CHECK(count >= 0)
);
CREATE TABLE prefs (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE INDEX idx_solve_twice_due ON solve_twice_queue(due_at);
";

pub fn default_db_path() -> Result<PathBuf> {
    let data_dir = dirs::data_local_dir()
        .ok_or_else(|| anyhow!("data directory unavailable; cannot resolve RustyLeet/progress.db"))?;
    Ok(data_dir.join("RustyLeet").join("progress.db"))
}

pub fn open(path: &Path) -> Result<Connection> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating database directory {}", parent.display()))?;
    }
    let mut conn = Connection::open(path)
        .with_context(|| format!("opening SQLite database {}", path.display()))?;
    migrate(&mut conn)?;
    Ok(conn)
}

pub fn open_in_memory() -> Result<Connection> {
    let mut conn = Connection::open_in_memory()?;
    migrate(&mut conn)?;
    Ok(conn)
}

pub fn migrate(conn: &mut Connection) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at INTEGER NOT NULL
        );",
    )?;
    let current: i64 = tx.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |r| r.get(0),
    )?;
    if current < SCHEMA_VERSION {
        tx.execute_batch(V1_SCHEMA)?;
        let applied_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        tx.execute(
            "INSERT INTO schema_migrations(version, applied_at) VALUES (?1, ?2)",
            (SCHEMA_VERSION, applied_at),
        )?;
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT_ID: AtomicU64 = AtomicU64::new(0);

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new() -> Self {
            let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "rustyleet-dsa-storage-{}-{}",
                std::process::id(),
                id
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self { path }
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn migrate_twice_is_idempotent() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(rows, 1);
        let version: i64 = conn
            .query_row("SELECT version FROM schema_migrations", [], |r| r.get(0))
            .unwrap();
        assert_eq!(version, SCHEMA_VERSION);
        let applied_at: i64 = conn
            .query_row("SELECT applied_at FROM schema_migrations", [], |r| r.get(0))
            .unwrap();
        assert!(applied_at > 1_600_000_000);
    }

    #[test]
    fn all_tables_and_index_exist() {
        let conn = open_in_memory().unwrap();
        let mut stmt = conn
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
            .unwrap();
        let tables: Vec<String> = stmt
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        for expected in [
            "activity_log",
            "lesson_progress",
            "mistake_log",
            "prefs",
            "schema_migrations",
            "sheet_status",
            "solve_twice_queue",
        ] {
            assert!(tables.iter().any(|t| t == expected), "missing {expected}");
        }
        let index_exists: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = 'idx_solve_twice_due'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(index_exists, 1);
        let cols: Vec<String> = conn
            .prepare("PRAGMA table_info(mistake_log)")
            .unwrap()
            .query_map([], |r| r.get::<_, String>(1))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        assert!(cols.iter().any(|c| c == "resolved_at"));
    }

    #[test]
    fn check_constraints_enforced() {
        let conn = open_in_memory().unwrap();
        assert!(
            conn.execute(
                "INSERT INTO solve_twice_queue(problem_id, interval_days, due_at) VALUES (1, 5, 0)",
                [],
            )
            .is_err()
        );
        assert!(
            conn.execute(
                "INSERT INTO solve_twice_queue(problem_id, interval_days, due_at) VALUES (1, 3, 0)",
                [],
            )
            .is_ok()
        );
        assert!(
            conn.execute(
                "INSERT INTO activity_log(date_iso, count) VALUES ('2026-12-30', -1)",
                [],
            )
            .is_err()
        );
        assert!(
            conn.execute(
                "INSERT INTO activity_log(date_iso, count) VALUES ('2026-12-30', 1)",
                [],
            )
            .is_ok()
        );
    }

    #[test]
    fn reopen_preserves_data_and_creates_parent_dirs() {
        let tmp = TempDir::new();
        let path = tmp.path.join("nested/deeper/progress.db");
        {
            let mut conn = open(&path).unwrap();
            migrate(&mut conn).unwrap();
            conn.execute(
                "INSERT INTO prefs(key, value) VALUES ('theme', 'dark')",
                [],
            )
            .unwrap();
        }
        let conn = open(&path).unwrap();
        let value: String = conn
            .query_row("SELECT value FROM prefs WHERE key = 'theme'", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(value, "dark");
    }

    #[test]
    fn default_db_path_ends_with_expected_suffix() {
        let path = default_db_path().unwrap();
        assert!(path.ends_with(Path::new("RustyLeet/progress.db")));
    }
}
