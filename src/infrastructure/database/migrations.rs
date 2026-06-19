use anyhow::Result;
use chrono::Utc;
use rusqlite::params;

const V1_SQL: &str = include_str!("../../../migrations/V1__initial_schema.sql");
const V2_SQL: &str = include_str!("../../../migrations/V2__sdlc_tables.sql");
const V3_SQL: &str = include_str!("../../../migrations/V3__feature_display_order.sql");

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
    vec![(1, V1_SQL), (2, V2_SQL), (3, V3_SQL)]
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
        assert!(versions.contains(&2));
        assert!(versions.contains(&3));
    }

    #[test]
    fn v3_backfills_display_order_in_insertion_order() {
        let conn = connection::open_in_memory().unwrap();
        run(&conn).unwrap();

        use crate::domain::feature::Feature;
        use crate::domain::ids::FeatureId;
        use crate::domain::{enums::SpecificationLevel, ids::ProjectId, project::Project};
        use crate::infrastructure::database::sqlite_feature_repository::SqliteFeatureRepository;
        use crate::ports::feature_repository::FeatureRepository;
        use crate::ports::project_repository::ProjectRepository;
        use chrono::Utc;

        let shared = std::sync::Arc::new(std::sync::Mutex::new(conn));
        let p1 = ProjectId::new();
        let p2 = ProjectId::new();
        let p_repo =
            crate::infrastructure::database::sqlite_project_repository::SqliteProjectRepository::new(
                shared.clone(),
            );
        p_repo
            .create(&Project::new(p1.clone(), "P1", SpecificationLevel::Basic, Utc::now()).unwrap())
            .unwrap();
        p_repo
            .create(&Project::new(p2.clone(), "P2", SpecificationLevel::Basic, Utc::now()).unwrap())
            .unwrap();

        let f_repo = SqliteFeatureRepository::new(shared.clone());
        for code in ["FUN-1", "FUN-2", "FUN-3"] {
            f_repo
                .create(&Feature::new(FeatureId::new(), p1.clone(), code, "t", Utc::now()).unwrap())
                .unwrap();
        }
        for code in ["FUN-A", "FUN-B"] {
            f_repo
                .create(&Feature::new(FeatureId::new(), p2.clone(), code, "t", Utc::now()).unwrap())
                .unwrap();
        }

        let conn_locked = shared.lock().unwrap();
        let mut stmt = conn_locked
            .prepare(
                "SELECT code, display_order FROM features WHERE project_id=?1 ORDER BY display_order",
            )
            .unwrap();
        let p1_rows: Vec<(String, i64)> = stmt
            .query_map([p1.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(
            p1_rows,
            vec![
                ("FUN-1".to_string(), 1),
                ("FUN-2".to_string(), 2),
                ("FUN-3".to_string(), 3)
            ]
        );

        let p2_rows: Vec<(String, i64)> = stmt
            .query_map([p2.to_string()], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(
            p2_rows,
            vec![("FUN-A".to_string(), 1), ("FUN-B".to_string(), 2)]
        );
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
