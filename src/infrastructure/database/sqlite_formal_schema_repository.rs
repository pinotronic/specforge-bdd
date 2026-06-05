use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    enums::SchemaKind,
    formal_schema::{FormalSchema, FormalSchemaRow},
    ids::{BusinessRuleId, FormalSchemaId},
};
use crate::ports::formal_schema_repository::FormalSchemaRepository;

pub struct SqliteFormalSchemaRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteFormalSchemaRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

fn kind_to_db(k: &SchemaKind) -> &'static str {
    match k {
        SchemaKind::State => "State",
        SchemaKind::Operation => "Operation",
    }
}

fn kind_from_db(s: &str) -> Result<SchemaKind> {
    match s {
        "State" => Ok(SchemaKind::State),
        "Operation" => Ok(SchemaKind::Operation),
        other => anyhow::bail!("Unknown schema kind: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl FormalSchemaRepository for SqliteFormalSchemaRepository {
    fn create(&self, schema: &FormalSchema) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO formal_schemas (
                id, rule_id, code, name, schema_kind,
                state_definition, invariants, preconditions, postconditions, transitions,
                created_at, updated_at
             ) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12)",
            params![
                schema.id().to_string(),
                schema.rule_id().to_string(),
                schema.code(),
                schema.name(),
                kind_to_db(schema.schema_kind()),
                schema.state_definition(),
                schema.invariants(),
                schema.preconditions(),
                schema.postconditions(),
                schema.transitions(),
                schema.created_at().to_rfc3339(),
                schema.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_rule(&self, rule_id: &BusinessRuleId) -> Result<Vec<FormalSchema>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, rule_id, code, name, schema_kind,
                    state_definition, invariants, preconditions, postconditions, transitions,
                    created_at, updated_at
             FROM formal_schemas WHERE rule_id=?1 ORDER BY rowid",
        )?;
        let schemas: Vec<FormalSchema> = stmt
            .query_map(params![rule_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                    row.get::<_, String>(8)?,
                    row.get::<_, String>(9)?,
                    row.get::<_, String>(10)?,
                    row.get::<_, String>(11)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(
                |(
                    id,
                    rid,
                    code,
                    name,
                    kind,
                    state_def,
                    inv,
                    pre,
                    post,
                    trans,
                    created,
                    updated,
                )| {
                    Some(FormalSchema::from_db(FormalSchemaRow {
                        id: id.parse().ok()?,
                        rule_id: rid.parse().ok()?,
                        code,
                        name,
                        schema_kind: kind_from_db(&kind).ok()?,
                        state_definition: state_def,
                        invariants: inv,
                        preconditions: pre,
                        postconditions: post,
                        transitions: trans,
                        created_at: parse_dt(&created).ok()?,
                        updated_at: parse_dt(&updated).ok()?,
                    }))
                },
            )
            .collect();
        Ok(schemas)
    }

    fn delete(&self, id: &FormalSchemaId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute(
            "DELETE FROM formal_schemas WHERE id=?1",
            params![id.to_string()],
        )?;
        if rows == 0 {
            anyhow::bail!("FormalSchema not found: {id}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        business_rule::BusinessRule,
        enums::SpecificationLevel,
        feature::Feature,
        ids::{BusinessRuleId, FeatureId, ProjectId},
        project::Project,
    };
    use crate::infrastructure::database::{
        connection, migrations, sqlite_business_rule_repository::SqliteBusinessRuleRepository,
        sqlite_feature_repository::SqliteFeatureRepository,
        sqlite_project_repository::SqliteProjectRepository,
    };
    use crate::ports::{
        business_rule_repository::BusinessRuleRepository, feature_repository::FeatureRepository,
        project_repository::ProjectRepository,
    };
    use chrono::Utc;

    fn setup() -> (Arc<Mutex<rusqlite::Connection>>, BusinessRuleId) {
        let conn = connection::open_in_memory().unwrap();
        migrations::run(&conn).unwrap();
        let conn = Arc::new(Mutex::new(conn));

        let project_id = ProjectId::new();
        let project = Project::new(
            project_id.clone(),
            "Test",
            SpecificationLevel::Basic,
            Utc::now(),
        )
        .unwrap();
        SqliteProjectRepository::new(conn.clone())
            .create(&project)
            .unwrap();

        let feature_id = FeatureId::new();
        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "F-1",
            "Feature",
            Utc::now(),
        )
        .unwrap();
        SqliteFeatureRepository::new(conn.clone())
            .create(&feature)
            .unwrap();

        let rule_id = BusinessRuleId::new();
        let rule = BusinessRule::new(
            rule_id.clone(),
            feature_id.clone(),
            "RN-001",
            "Regla de prueba",
            "Descripción de prueba",
            Utc::now(),
        )
        .unwrap();
        SqliteBusinessRuleRepository::new(conn.clone())
            .create(&rule)
            .unwrap();

        (conn, rule_id)
    }

    #[test]
    fn can_create_and_list_schemas() {
        let (conn, rule_id) = setup();
        let repo = SqliteFormalSchemaRepository::new(conn);
        let schema = FormalSchema::new(
            FormalSchemaId::new(),
            rule_id.clone(),
            "ES-001",
            "Estado del pedido",
            SchemaKind::State,
            Utc::now(),
        )
        .unwrap();
        repo.create(&schema).unwrap();

        let list = repo.list_by_rule(&rule_id).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].code(), "ES-001");
        assert_eq!(list[0].name(), "Estado del pedido");
    }

    #[test]
    fn can_delete_schema() {
        let (conn, rule_id) = setup();
        let repo = SqliteFormalSchemaRepository::new(conn);
        let schema = FormalSchema::new(
            FormalSchemaId::new(),
            rule_id.clone(),
            "ES-001",
            "Estado del pedido",
            SchemaKind::State,
            Utc::now(),
        )
        .unwrap();
        repo.create(&schema).unwrap();
        repo.delete(schema.id()).unwrap();
        assert!(repo.list_by_rule(&rule_id).unwrap().is_empty());
    }

    #[test]
    fn schema_kind_roundtrips() {
        let (conn, rule_id) = setup();
        let repo = SqliteFormalSchemaRepository::new(conn);

        let state_schema = FormalSchema::new(
            FormalSchemaId::new(),
            rule_id.clone(),
            "ES-001",
            "Estado",
            SchemaKind::State,
            Utc::now(),
        )
        .unwrap();
        repo.create(&state_schema).unwrap();

        let op_schema = FormalSchema::new(
            FormalSchemaId::new(),
            rule_id.clone(),
            "OP-001",
            "Operación",
            SchemaKind::Operation,
            Utc::now(),
        )
        .unwrap();
        repo.create(&op_schema).unwrap();

        let list = repo.list_by_rule(&rule_id).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].schema_kind(), &SchemaKind::State);
        assert_eq!(list[1].schema_kind(), &SchemaKind::Operation);
    }

    #[test]
    fn state_definition_persists() {
        let (conn, rule_id) = setup();
        let repo = SqliteFormalSchemaRepository::new(conn);

        let mut schema = FormalSchema::new(
            FormalSchemaId::new(),
            rule_id.clone(),
            "ES-001",
            "Estado del pedido",
            SchemaKind::State,
            Utc::now(),
        )
        .unwrap();
        schema.set_state_definition("Pedido = { id: Id; estado: Estado }", Utc::now());
        repo.create(&schema).unwrap();

        let list = repo.list_by_rule(&rule_id).unwrap();
        assert_eq!(
            list[0].state_definition(),
            "Pedido = { id: Id; estado: Estado }"
        );
    }
}
