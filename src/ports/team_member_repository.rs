use anyhow::Result;

use crate::domain::{
    ids::{ProjectId, TeamMemberId},
    team_member::TeamMember,
};

pub trait TeamMemberRepository {
    fn create(&self, member: &TeamMember) -> Result<()>;
    fn list_by_project(&self, project_id: &ProjectId) -> Result<Vec<TeamMember>>;
    fn delete(&self, id: &TeamMemberId) -> Result<()>;
}
