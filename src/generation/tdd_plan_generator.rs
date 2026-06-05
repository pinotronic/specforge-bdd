use crate::generation::export_data::ProjectExportData;

pub struct TddPlanMarkdownGenerator;

impl TddPlanMarkdownGenerator {
    pub fn generate(data: &ProjectExportData) -> String {
        let mut out = String::new();

        out.push_str(&format!("# Plan TDD — {}\n\n", data.project.name()));
        out.push_str(&format!(
            "**Versión:** {}  \n**Exportado:** {}  \n\n---\n\n",
            data.project.version(),
            data.exported_at.format("%Y-%m-%d %H:%M UTC"),
        ));

        for feat_data in &data.features {
            let f = &feat_data.feature;
            out.push_str(&format!(
                "## Funcionalidad: {} — {}\n\n",
                f.code(),
                f.title()
            ));

            for rd in &feat_data.rules {
                let r = &rd.rule;
                out.push_str(&format!(
                    "### Regla {} — {}\n\n{}\n\n",
                    r.code(),
                    r.title(),
                    r.description()
                ));

                if rd.scenarios.is_empty() {
                    out.push_str("_Sin escenarios definidos._\n\n");
                    continue;
                }

                for (i, scenario) in rd.scenarios.iter().enumerate() {
                    let test_num = i + 1;
                    out.push_str(&format!(
                        "#### TDD-{:03}: {}\n\n",
                        test_num,
                        scenario.title()
                    ));
                    out.push_str(&format!(
                        "**Tipo sugerido:** {}  \n**Escenario BDD:** {} — {}  \n\n",
                        infer_test_type(scenario),
                        scenario.code(),
                        scenario.title(),
                    ));
                    if scenario.has_given_steps() {
                        out.push_str(&format!(
                            "**Dado:** {}  \n",
                            scenario.given_steps()[0].text()
                        ));
                    }
                    if scenario.has_when_steps() {
                        out.push_str(&format!(
                            "**Cuando:** {}  \n",
                            scenario.when_steps()[0].text()
                        ));
                    }
                    if scenario.has_then_steps() {
                        out.push_str(&format!(
                            "**Entonces:** {}  \n\n",
                            scenario.then_steps()[0].text()
                        ));
                    }
                }
            }
        }

        out
    }
}

fn infer_test_type(scenario: &crate::domain::scenario::Scenario) -> &'static str {
    use crate::domain::enums::ScenarioKind;
    match scenario.scenario_kind() {
        ScenarioKind::Acceptance => "Aceptación",
        ScenarioKind::Error => "Unitaria",
        ScenarioKind::Boundary => "Unitaria",
        ScenarioKind::Alternate => "Integración",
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
            "Gestión de pagos",
            SpecificationLevel::Basic,
            now,
        )
        .unwrap();

        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "FUN-001",
            "Procesar pagos",
            now,
        )
        .unwrap();

        let rule = BusinessRule::new(
            rule_id.clone(),
            feature_id.clone(),
            "RN-001",
            "Monto positivo",
            "Solo se procesan montos mayores a cero",
            now,
        )
        .unwrap();

        let mut scenario = Scenario::new(
            ScenarioId::new(),
            rule_id.clone(),
            "ESC-001",
            "Aceptar pago válido",
            ScenarioKind::Acceptance,
            now,
        )
        .unwrap();
        scenario.add_given_step("que el monto es 100", now).unwrap();
        scenario.add_when_step("se procesa el pago", now).unwrap();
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
    fn plan_starts_with_heading() {
        let out = TddPlanMarkdownGenerator::generate(&make_data());
        assert!(out.starts_with("# Plan TDD — Gestión de pagos"));
    }

    #[test]
    fn plan_contains_feature_section() {
        let out = TddPlanMarkdownGenerator::generate(&make_data());
        assert!(out.contains("## Funcionalidad: FUN-001 — Procesar pagos"));
    }

    #[test]
    fn plan_contains_rule_section() {
        let out = TddPlanMarkdownGenerator::generate(&make_data());
        assert!(out.contains("### Regla RN-001 — Monto positivo"));
    }

    #[test]
    fn plan_contains_tdd_case_with_steps() {
        let out = TddPlanMarkdownGenerator::generate(&make_data());
        assert!(out.contains("#### TDD-001: Aceptar pago válido"));
        assert!(out.contains("que el monto es 100"));
        assert!(out.contains("el pago queda registrado"));
    }
}
