pub mod repo;

use std::path::Path;

use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::Connection;

use crate::error::AppError;

pub type Pool = r2d2::Pool<SqliteConnectionManager>;

const MIGRATIONS: &[(&str, &str)] = &[
    ("0001_init", include_str!("migrations/0001_init.sql")),
    (
        "0002_settings_secrets",
        include_str!("migrations/0002_settings_secrets.sql"),
    ),
    (
        "0003_stack_entries",
        include_str!("migrations/0003_stack_entries.sql"),
    ),
    ("0004_mockups", include_str!("migrations/0004_mockups.sql")),
];

pub fn init_pool(db_dir: &Path) -> Result<Pool, AppError> {
    std::fs::create_dir_all(db_dir).map_err(AppError::Io)?;
    let db_path = db_dir.join("anvilcrest.sqlite3");

    let manager = SqliteConnectionManager::file(&db_path)
        .with_init(|conn| conn.execute_batch("PRAGMA foreign_keys = ON;"));
    let pool = r2d2::Pool::new(manager).map_err(|e| AppError::Db(e.to_string()))?;

    let conn = pool.get().map_err(|e| AppError::Db(e.to_string()))?;
    run_migrations(&conn)?;

    Ok(pool)
}

fn run_migrations(conn: &Connection) -> Result<(), AppError> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS _migrations (name TEXT PRIMARY KEY, applied_at INTEGER NOT NULL)",
        [],
    )
    .map_err(|e| AppError::Db(e.to_string()))?;

    for (name, sql) in MIGRATIONS {
        let already_applied: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM _migrations WHERE name = ?1)",
                [name],
                |row| row.get(0),
            )
            .map_err(|e| AppError::Db(e.to_string()))?;

        if already_applied {
            continue;
        }

        conn.execute_batch(sql).map_err(|e| AppError::Db(e.to_string()))?;
        conn.execute(
            "INSERT INTO _migrations (name, applied_at) VALUES (?1, strftime('%s','now'))",
            [name],
        )
        .map_err(|e| AppError::Db(e.to_string()))?;
    }

    Ok(())
}
