use crate::generation::export_data::ProjectExportData;

pub struct TraceabilityMarkdownGenerator;

impl TraceabilityMarkdownGenerator {
    pub fn generate(data: &ProjectExportData) -> String {
        let mut out = String::new();

        out.push_str(&format!(
            "# Matriz de Trazabilidad — {}\n\n",
            data.project.name()
        ));
        out.push_str(&format!(
            "**Versión:** {}  \n**Exportado:** {}  \n\n---\n\n",
            data.project.version(),
            data.exported_at.format("%Y-%m-%d %H:%M UTC"),
        ));

        out.push_str("| Funcionalidad | Regla | Escenario | Tipo de escenario |\n");
        out.push_str("|---|---|---|---|\n");

        for feat_data in &data.features {
            let f = &feat_data.feature;
            for rd in &feat_data.rules {
                let r = &rd.rule;
                if rd.scenarios.is_empty() {
                    out.push_str(&format!(
                        "| {} {} | {} {} | _Sin escenarios_ | — |\n",
                        f.code(),
                        f.title(),
                        r.code(),
                        r.title(),
                    ));
                } else {
                    for scenario in &rd.scenarios {
                        out.push_str(&format!(
                            "| {} {} | {} {} | {} {} | {} |\n",
                            f.code(),
                            f.title(),
                            r.code(),
                            r.title(),
                            scenario.code(),
                            scenario.title(),
                            scenario.scenario_kind(),
                        ));
                    }
                }
            }
        }

        out.push('\n');
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        business_rule::BusinessRule,
        enums::{ScenarioKind, SpecificationLevel},
        feature::Feature,
        ids::{BusinessRuleId, FeatureId, ProjectId, ScenarioId},
        project::Project,
        scenario::Scenario,
    };
    use crate::generation::export_data::{FeatureExportData, RuleExportData};
    use chrono::Utc;

    fn make_data() -> ProjectExportData {
        let now = Utc::now();
        let project_id = ProjectId::new();
        let feature_id = FeatureId::new();
        let rule_id = BusinessRuleId::new();

        let project = Project::new(
            project_id.clone(),
            "Sistema de inventario",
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
            rule_id.clone(),
            feature_id.clone(),
            "RN-001",
            "Código único",
            "Sin duplicados",
            now,
        )
        .unwrap();

        let scenario = Scenario::new(
            ScenarioId::new(),
            rule_id.clone(),
            "ESC-001",
            "Crear producto nuevo",
            ScenarioKind::Acceptance,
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
                    scenarios: vec![scenario],
                }],
            }],
            exported_at: now,
        }
    }

    #[test]
    fn matrix_starts_with_heading() {
        let out = TraceabilityMarkdownGenerator::generate(&make_data());
        assert!(out.starts_with("# Matriz de Trazabilidad"));
    }

    #[test]
    fn matrix_contains_table_header() {
        let out = TraceabilityMarkdownGenerator::generate(&make_data());
        assert!(out.contains("| Funcionalidad | Regla | Escenario | Tipo de escenario |"));
    }

    #[test]
    fn matrix_contains_all_elements() {
        let out = TraceabilityMarkdownGenerator::generate(&make_data());
        assert!(out.contains("FUN-001"));
        assert!(out.contains("RN-001"));
        assert!(out.contains("ESC-001"));
        assert!(out.contains("Aceptación"));
    }

    #[test]
    fn matrix_marks_missing_scenarios() {
        let now = Utc::now();
        let project_id = ProjectId::new();
        let feature_id = FeatureId::new();
        let project =
            Project::new(project_id.clone(), "Test", SpecificationLevel::Basic, now).unwrap();
        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "FUN-001",
            "Feature",
            now,
        )
        .unwrap();
        let rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "RN-001",
            "Regla",
            "Desc",
            now,
        )
        .unwrap();
        let data = ProjectExportData {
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
        };
        let out = TraceabilityMarkdownGenerator::generate(&data);
        assert!(out.contains("Sin escenarios"));
    }
}
