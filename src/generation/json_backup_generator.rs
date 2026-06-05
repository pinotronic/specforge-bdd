use crate::generation::export_data::ProjectExportData;

pub struct JsonBackupGenerator;

impl JsonBackupGenerator {
    pub fn generate(data: &ProjectExportData) -> String {
        let envelope = serde_json::json!({
            "specforge_version": env!("CARGO_PKG_VERSION"),
            "exported_at": data.exported_at.to_rfc3339(),
            "project": serde_json::to_value(&data.project).unwrap_or(serde_json::Value::Null),
            "actors": serde_json::to_value(&data.actors).unwrap_or(serde_json::Value::Array(vec![])),
            "features": serde_json::to_value(&data.features).unwrap_or(serde_json::Value::Array(vec![])),
        });
        serde_json::to_string_pretty(&envelope).unwrap_or_default()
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
    use crate::generation::export_data::{FeatureExportData, RuleExportData};
    use chrono::Utc;

    fn make_data() -> ProjectExportData {
        let now = Utc::now();
        let project_id = ProjectId::new();
        let feature_id = FeatureId::new();
        let project = Project::new(
            project_id.clone(),
            "Respaldo test",
            SpecificationLevel::Basic,
            now,
        )
        .unwrap();
        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "FUN-001",
            "Alta de producto",
            now,
        )
        .unwrap();
        let rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "RN-001",
            "Código único",
            "Sin duplicados",
            now,
        )
        .unwrap();
        ProjectExportData {
            project,
            actors: vec![],
            features: vec![FeatureExportData {
                feature,
                rules: vec![RuleExportData {
                    rule,
                    examples: vec![],
                    scenarios: vec![],
                }],
            }],
            exported_at: now,
        }
    }

    #[test]
    fn backup_is_valid_json() {
        let json_str = JsonBackupGenerator::generate(&make_data());
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert!(parsed.is_object());
    }

    #[test]
    fn backup_contains_project_name() {
        let json_str = JsonBackupGenerator::generate(&make_data());
        assert!(json_str.contains("Respaldo test"));
    }

    #[test]
    fn backup_contains_specforge_version() {
        let json_str = JsonBackupGenerator::generate(&make_data());
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert!(parsed["specforge_version"].is_string());
    }

    #[test]
    fn backup_contains_exported_at() {
        let json_str = JsonBackupGenerator::generate(&make_data());
        let parsed: serde_json::Value = serde_json::from_str(&json_str).unwrap();
        assert!(parsed["exported_at"].is_string());
    }
}
