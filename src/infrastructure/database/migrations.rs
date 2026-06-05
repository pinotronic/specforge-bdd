use anyhow::Result;
use chrono::Utc;
use rusqlite::params;

const V1_SQL: &str = include_str!("../../../migrations/V1__initial_schema.sql");

pub fn run(conn: &rusqlite::Connection) -> Result<()> {
    // Bootstrap: ensure the migrations tracking table exists before applying anything
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version    INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    let applied = applied_versions(conn)?;

    for (version, sql) in all_migrations() {
        if !applied.contains(&version) {
            conn.execute_batch(sql)?;
            conn.execute(
                "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, ?2)",
                params![version, Utc::now().to_rfc3339()],
            )?;
        }
    }

    Ok(())
}

fn applied_versions(conn: &rusqlite::Connection) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare("SELECT version FROM schema_migrations")?;
    let versions: Vec<i64> = stmt
        .query_map([], |row| row.get(0))?
        .filter_map(|r| r.ok())
        .collect();
    Ok(versions)
}

fn all_migrations() -> Vec<(i64, &'static str)> {
    vec![(1, V1_SQL)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::connection;

    #[test]
    fn migrations_run_successfully() {
        let conn = connection::open_in_memory().unwrap();
        run(&conn).expect("migrations should succeed");
    }

    #[test]
    fn migrations_are_idempotent() {
        let conn = connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        run(&conn).expect("running migrations twice should be safe");
    }

    #[test]
    fn migration_version_is_recorded() {
        let conn = connection::open_in_memory().unwrap();
        run(&conn).unwrap();
        let versions = applied_versions(&conn).unwrap();
        assert!(versions.contains(&1));
    }

    #[test]
    fn all_expected_tables_exist_after_migration() {
        let conn = connection::open_in_memory().unwrap();
        run(&conn).unwrap();

        let tables = [
            "projects",
            "actors",
            "glossary_terms",
            "features",
            "business_rules",
            "examples",
            "scenarios",
            "scenario_steps",
            "formal_schemas",
            "tdd_test_cases",
            "validation_warnings",
            "exports",
        ];

        for table in &tables {
            let count: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    params![table],
                    |r| r.get(0),
                )
                .unwrap_or(0);
            assert_eq!(count, 1, "Table '{table}' should exist after migration");
        }
    }
}
