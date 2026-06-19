use serde::{Deserialize, Serialize};
use std::{fmt, str::FromStr};
use uuid::Uuid;

macro_rules! typed_id {
    ($name:ident) => {
        #[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
        pub struct $name(Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            pub fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            pub fn as_uuid(&self) -> &Uuid {
                &self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(Self(s.parse()?))
            }
        }
    };
}

typed_id!(ProjectId);
typed_id!(ActorId);
typed_id!(FeatureId);
typed_id!(BusinessRuleId);
typed_id!(ExampleId);
typed_id!(ScenarioId);
typed_id!(ScenarioStepId);
typed_id!(FormalSchemaId);
typed_id!(TddTestCaseId);
typed_id!(GlossaryTermId);
typed_id!(ExportId);
typed_id!(WarningId);
typed_id!(TeamMemberId);
typed_id!(TaskId);
typed_id!(NfRequirementId);
typed_id!(RiskItemId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_ids_are_unique() {
        let id1 = ProjectId::new();
        let id2 = ProjectId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn actor_ids_are_unique() {
        let id1 = ActorId::new();
        let id2 = ActorId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn feature_ids_are_unique() {
        let id1 = FeatureId::new();
        let id2 = FeatureId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn business_rule_ids_are_unique() {
        let id1 = BusinessRuleId::new();
        let id2 = BusinessRuleId::new();
        assert_ne!(id1, id2);
    }

    #[test]
    fn id_displays_as_uuid_string() {
        let id = ProjectId::new();
        let s = id.to_string();
        assert_eq!(s.len(), 36);
    }

    #[test]
    fn id_roundtrips_through_string() {
        let id = ProjectId::new();
        let s = id.to_string();
        let parsed: ProjectId = s.parse().unwrap();
        assert_eq!(id, parsed);
    }

    #[test]
    fn id_default_equals_new() {
        let id: ProjectId = ProjectId::default();
        assert!(!id.as_uuid().is_nil());
    }
}
