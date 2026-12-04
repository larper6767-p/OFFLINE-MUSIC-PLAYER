use std::collections::HashSet;

use rusqlite::{params, Connection};

use crate::error::AppError;

struct Migration {
    version: i64,
    name: &'static str,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "initial_settings",
        sql: include_str!("migrations/001_initial.sql"),
    },
    Migration {
        version: 2,
        name: "library",
        sql: include_str!("migrations/002_library.sql"),
    },
];

pub fn apply(connection: &mut Connection) -> Result<(), AppError> {
    connection.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );",
    )?;

    let applied = {
        let mut statement = connection.prepare("SELECT version FROM schema_migrations")?;
        let versions = statement
            .query_map([], |row| row.get::<_, i64>(0))?
            .collect::<Result<HashSet<_>, _>>()?;
        versions
    };

    let latest = MIGRATIONS.last().map_or(0, |migration| migration.version);
    if applied.iter().any(|version| *version > latest) {
        return Err(AppError::Validation(
            "database schema is newer than this version of the app".into(),
        ));
    }

    for migration in MIGRATIONS {
        if applied.contains(&migration.version) {
            continue;
        }

        let transaction = connection.transaction()?;
        transaction.execute_batch(migration.sql)?;
        transaction.execute(
            "INSERT INTO schema_migrations (version, name) VALUES (?1, ?2)",
            params![migration.version, migration.name],
        )?;
        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open() -> Connection {
        Connection::open_in_memory().expect("open in-memory database")
    }

    fn table_exists(connection: &Connection, name: &str) -> bool {
        connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
                params![name],
                |row| row.get::<_, i64>(0),
            )
            .expect("query table")
            > 0
    }

    #[test]
    fn fresh_database_gets_schema_and_library_tables() {
        let mut connection = open();
        apply(&mut connection).expect("apply migrations");

        for table in ["settings", "artists", "albums", "genres", "tracks"] {
            assert!(table_exists(&connection, table), "missing {table} table");
        }

        let applied_version: i64 = connection
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("query schema version");
        assert_eq!(applied_version, 2);
    }

    #[test]
    fn migration_002_applies_on_top_of_001() {
        let mut connection = open();
        connection
            .execute_batch(
                "CREATE TABLE schema_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
                );",
            )
            .expect("create migration table");
        connection
            .execute_batch(MIGRATIONS[0].sql)
            .expect("apply migration 001");
        connection
            .execute(
                "INSERT INTO schema_migrations (version, name) VALUES (?1, ?2)",
                params![MIGRATIONS[0].version, MIGRATIONS[0].name],
            )
            .expect("record migration 001");

        apply(&mut connection).expect("apply migration 002");

        assert!(table_exists(&connection, "tracks"));
        let applied_version: i64 = connection
            .query_row("SELECT MAX(version) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("query schema version");
        assert_eq!(applied_version, 2);
    }

    #[test]
    fn migrations_are_idempotent() {
        let mut connection = open();
        apply(&mut connection).expect("first apply");
        connection
            .execute(
                "INSERT INTO settings (key, value) VALUES ('theme', 'light')",
                [],
            )
            .expect("insert setting");

        apply(&mut connection).expect("second apply");

        let migration_count: i64 = connection
            .query_row("SELECT COUNT(*) FROM schema_migrations", [], |row| {
                row.get(0)
            })
            .expect("count migrations");
        assert_eq!(migration_count, 2);

        let theme: String = connection
            .query_row(
                "SELECT value FROM settings WHERE key = 'theme'",
                [],
                |row| row.get(0),
            )
            .expect("read theme");
        assert_eq!(theme, "light");
    }

    #[test]
    fn rejects_a_database_from_a_newer_app() {
        let mut connection = open();
        connection
            .execute_batch(
                "CREATE TABLE schema_migrations (
                    version INTEGER PRIMARY KEY,
                    name TEXT NOT NULL,
                    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
                );
                INSERT INTO schema_migrations (version, name) VALUES (99, 'future');",
            )
            .expect("seed newer schema");

        let error = apply(&mut connection).expect_err("must reject newer schema");
        assert!(matches!(error, AppError::Validation(_)));
    }
}
