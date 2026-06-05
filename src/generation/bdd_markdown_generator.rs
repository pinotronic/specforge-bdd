use crate::generation::export_data::ProjectExportData;

pub struct BddMarkdownGenerator;

impl BddMarkdownGenerator {
    pub fn generate(data: &ProjectExportData) -> String {
        let mut out = String::new();

        out.push_str(&format!(
            "# Especificación BDD — {}\n\n",
            data.project.name()
        ));
        out.push_str(&format!(
            "**Versión:** {}  \n**Exportado:** {}  \n\n---\n\n",
            data.project.version(),
            data.exported_at.format("%Y-%m-%d %H:%M UTC"),
        ));

        for feat_data in &data.features {
            let f = &feat_data.feature;
            out.push_str(&format!(
                "## Característica: {} ({})\n\n",
                f.title(),
                f.code()
            ));

            for rd in &feat_data.rules {
                let r = &rd.rule;
                out.push_str(&format!(
                    "### Regla: {} ({})\n\n{}\n\n",
                    r.title(),
                    r.code(),
                    r.description()
                ));

                for scenario in &rd.scenarios {
                    out.push_str(&format!(
                        "#### Escenario: {} ({})\n\n**Tipo:** {}  \n\n",
                        scenario.title(),
                        scenario.code(),
                        scenario.scenario_kind()
                    ));

                    let raw = scenario.raw_gherkin();
                    if !raw.is_empty() {
                        out.push_str(&format!("```gherkin\n{raw}\n```\n\n"));
                    } else if scenario.has_given_steps()
                        || scenario.has_when_steps()
                        || scenario.has_then_steps()
                    {
                        out.push_str("```gherkin\n");
                        for step in scenario.given_steps() {
                            out.push_str(&format!(
                                "{} {}\n",
                                step.keyword().in_spanish(),
                                step.text()
                            ));
                        }
                        for step in scenario.when_steps() {
                            out.push_str(&format!(
                                "{} {}\n",
                                step.keyword().in_spanish(),
                                step.text()
                            ));
                        }
                        for step in scenario.then_steps() {
                            out.push_str(&format!(
                                "{} {}\n",
                                step.keyword().in_spanish(),
                                step.text()
                            ));
                        }
                        out.push_str("```\n\n");
                    }
                }
            }
        }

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

    fn make_data_with_scenario() -> ProjectExportData {
        let now = Utc::now();
        let project_id = ProjectId::new();
        let feature_id = FeatureId::new();
        let rule_id = BusinessRuleId::new();

        let project = Project::new(
            project_id.clone(),
            "Sistema de pagos",
            SpecificationLevel::Basic,
            now,
        )
        .unwrap();

        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "FUN-001",
            "Procesamiento de pagos",
            now,
        )
        .unwrap();

        let rule = BusinessRule::new(
            rule_id.clone(),
            feature_id.clone(),
            "RN-001",
            "El monto debe ser positivo",
            "No se procesan montos negativos ni cero",
            now,
        )
        .unwrap();

        let mut scenario = Scenario::new(
            ScenarioId::new(),
            rule_id.clone(),
            "ESC-001",
            "Procesar pago válido",
            ScenarioKind::Acceptance,
            now,
        )
        .unwrap();
        scenario
            .add_given_step("que el saldo es suficiente", now)
            .unwrap();
        scenario
            .add_when_step("se procesa un pago de 100", now)
            .unwrap();
        scenario
            .add_then_step("el pago queda registrado", now)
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
    fn document_starts_with_project_name() {
        let out = BddMarkdownGenerator::generate(&make_data_with_scenario());
        assert!(out.starts_with("# Especificación BDD — Sistema de pagos"));
    }

    #[test]
    fn document_contains_feature_section() {
        let out = BddMarkdownGenerator::generate(&make_data_with_scenario());
        assert!(out.contains("## Característica: Procesamiento de pagos (FUN-001)"));
    }

    #[test]
    fn document_contains_rule_section() {
        let out = BddMarkdownGenerator::generate(&make_data_with_scenario());
        assert!(out.contains("### Regla: El monto debe ser positivo (RN-001)"));
    }

    #[test]
    fn document_contains_scenario_with_steps() {
        let out = BddMarkdownGenerator::generate(&make_data_with_scenario());
        assert!(out.contains("Escenario: Procesar pago válido"));
        assert!(out.contains("Dado que el saldo es suficiente"));
        assert!(out.contains("Cuando se procesa un pago de 100"));
        assert!(out.contains("Entonces el pago queda registrado"));
    }
}
