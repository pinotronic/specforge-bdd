use std::sync::{Arc, Mutex};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::params;

use crate::domain::{
    actor::{Actor, ActorRow},
    enums::ActorKind,
    ids::{ActorId, ProjectId},
};
use crate::ports::actor_repository::ActorRepository;

pub struct SqliteActorRepository {
    conn: Arc<Mutex<rusqlite::Connection>>,
}

impl SqliteActorRepository {
    pub fn new(conn: Arc<Mutex<rusqlite::Connection>>) -> Self {
        Self { conn }
    }
}

fn kind_to_db(kind: &ActorKind) -> &'static str {
    match kind {
        ActorKind::Person => "Person",
        ActorKind::ExternalSystem => "ExternalSystem",
        ActorKind::AutomatedProcess => "AutomatedProcess",
    }
}

fn kind_from_db(s: &str) -> Result<ActorKind> {
    match s {
        "Person" => Ok(ActorKind::Person),
        "ExternalSystem" => Ok(ActorKind::ExternalSystem),
        "AutomatedProcess" => Ok(ActorKind::AutomatedProcess),
        other => anyhow::bail!("Unknown actor kind: '{other}'"),
    }
}

fn parse_dt(s: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|dt| dt.with_timezone(&Utc))
        .with_context(|| format!("Invalid timestamp: '{s}'"))
}

impl ActorRepository for SqliteActorRepository {
    fn create(&self, actor: &Actor) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute(
            "INSERT INTO actors (id, project_id, name, kind, description, permissions, created_at, updated_at)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![
                actor.id().to_string(),
                actor.project_id().to_string(),
                actor.name(),
                kind_to_db(actor.kind()),
                actor.description(),
                actor.permissions(),
                actor.created_at().to_rfc3339(),
                actor.updated_at().to_rfc3339(),
            ],
        )?;
        Ok(())
    }

    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<Actor>> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let mut stmt = conn.prepare(
            "SELECT id, project_id, name, kind, description, permissions, created_at, updated_at
             FROM actors WHERE project_id=?1 ORDER BY rowid",
        )?;
        let actors: Vec<Actor> = stmt
            .query_map(params![project_id.to_string()], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                ))
            })?
            .filter_map(|r| r.ok())
            .filter_map(|(id, pid, name, kind, desc, perms, created, updated)| {
                Some(Actor::from_db(ActorRow {
                    id: id.parse().ok()?,
                    project_id: pid.parse().ok()?,
                    name,
                    kind: kind_from_db(&kind).ok()?,
                    description: desc,
                    permissions: perms,
                    created_at: parse_dt(&created).ok()?,
                    updated_at: parse_dt(&updated).ok()?,
                }))
            })
            .collect();
        Ok(actors)
    }

    fn delete(&self, id: &ActorId) -> Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let rows = conn.execute("DELETE FROM actors WHERE id=?1", params![id.to_string()])?;
        if rows == 0 {
            anyhow::bail!("Actor not found: {id}");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        enums::{ActorKind, SpecificationLevel},
        ids::ProjectId,
        project::Project,
    };
    use crate::infrastructure::database::{
        connection, migrations, sqlite_project_repository::SqliteProjectRepository,
    };
    use crate::ports::project_repository::ProjectRepository;
    use chrono::Utc;

    fn setup() -> (Arc<Mutex<rusqlite::Connection>>, ProjectId) {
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
        (conn, project_id)
    }

    #[test]
    fn can_create_and_list_actors() {
        let (conn, project_id) = setup();
        let repo = SqliteActorRepository::new(conn);
        let actor = Actor::new(
            ActorId::new(),
            project_id.clone(),
            "Cliente",
            ActorKind::Person,
            Utc::now(),
        )
        .unwrap();
        repo.create(&actor).unwrap();

        let list = repo.list_by_project(&project_id).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].name(), "Cliente");
    }

    #[test]
    fn can_delete_actor() {
        let (conn, project_id) = setup();
        let repo = SqliteActorRepository::new(conn);
        let actor = Actor::new(
            ActorId::new(),
            project_id.clone(),
            "A",
            ActorKind::Person,
            Utc::now(),
        )
        .unwrap();
        repo.create(&actor).unwrap();
        repo.delete(actor.id()).unwrap();
        assert!(repo.list_by_project(&project_id).unwrap().is_empty());
    }

    #[test]
    fn actor_kind_roundtrips_through_db() {
        let (conn, project_id) = setup();
        let repo = SqliteActorRepository::new(conn);
        let actor = Actor::new(
            ActorId::new(),
            project_id.clone(),
            "Sistema",
            ActorKind::ExternalSystem,
            Utc::now(),
        )
        .unwrap();
        repo.create(&actor).unwrap();
        let found = repo.list_by_project(&project_id).unwrap();
        assert_eq!(found[0].kind(), &ActorKind::ExternalSystem);
    }
}
