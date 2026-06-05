use chrono::{DateTime, Utc};

use crate::domain::{business_rule::BusinessRule, feature::Feature};

pub struct TddRuleInput<'a> {
    pub feature: &'a Feature,
    pub rules: &'a [BusinessRule],
}

pub struct TddFromRulesGenerator;

impl TddFromRulesGenerator {
    pub fn generate(
        project_name: &str,
        project_version: u32,
        exported_at: DateTime<Utc>,
        inputs: &[TddRuleInput<'_>],
    ) -> String {
        let mut out = String::new();

        out.push_str(&format!("# Plan TDD — {project_name}\n\n"));
        out.push_str(&format!(
            "**Versión:** {}  \n**Exportado:** {}  \n\n---\n\n",
            project_version,
            exported_at.format("%Y-%m-%d %H:%M UTC"),
        ));

        if inputs.is_empty() {
            out.push_str("_No hay funcionalidades registradas._\n");
            return out;
        }

        let mut counter: usize = 1;

        for input in inputs {
            let f = input.feature;
            out.push_str(&format!(
                "## Funcionalidad: {} — {}\n\n",
                f.code(),
                f.title()
            ));

            if input.rules.is_empty() {
                out.push_str("_Sin reglas de negocio definidas._\n\n");
                continue;
            }

            for rule in input.rules {
                out.push_str(&format!(
                    "### Regla {} — {}\n\n{}\n\n",
                    rule.code(),
                    rule.title(),
                    rule.description()
                ));

                out.push_str(&format!(
                    "#### TDD-{:03}: Aceptar cuando {}\n\n",
                    counter,
                    rule.title()
                ));
                out.push_str("**Tipo:** Unitaria  \n");
                out.push_str("**Dado:** el componente recibe datos que cumplen la regla  \n");
                out.push_str("**Cuando:** se ejecuta la validación  \n");
                out.push_str(&format!("**Entonces:** {}  \n\n", rule.description()));
                counter += 1;

                out.push_str(&format!(
                    "#### TDD-{:03}: Rechazar cuando no se cumple {}\n\n",
                    counter,
                    rule.title()
                ));
                out.push_str("**Tipo:** Unitaria  \n");
                out.push_str("**Dado:** el componente recibe datos que violan la regla  \n");
                out.push_str("**Cuando:** se ejecuta la validación  \n");
                out.push_str("**Entonces:** el sistema devuelve un error claro  \n\n");
                counter += 1;
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ids::{BusinessRuleId, FeatureId, ProjectId};
    use chrono::Utc;

    fn make_feature() -> Feature {
        Feature::new(
            FeatureId::new(),
            ProjectId::new(),
            "FUN-001",
            "Registro de técnicos",
            Utc::now(),
        )
        .unwrap()
    }

    fn make_rule(feature_id: &FeatureId) -> BusinessRule {
        BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "RN-001",
            "Correo único",
            "El sistema rechaza registros con correo duplicado",
            Utc::now(),
        )
        .unwrap()
    }

    #[test]
    fn plan_starts_with_heading() {
        let feature = make_feature();
        let rules = [make_rule(feature.id())];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("Mi sistema", 1, Utc::now(), &inputs);
        assert!(out.starts_with("# Plan TDD — Mi sistema\n"));
    }

    #[test]
    fn plan_contains_feature_section() {
        let feature = make_feature();
        let rules = [make_rule(feature.id())];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("## Funcionalidad: FUN-001 — Registro de técnicos"));
    }

    #[test]
    fn plan_contains_rule_section() {
        let feature = make_feature();
        let rules = [make_rule(feature.id())];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("### Regla RN-001 — Correo único"));
    }

    #[test]
    fn plan_generates_two_cases_per_rule() {
        let feature = make_feature();
        let rules = [make_rule(feature.id())];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("#### TDD-001: Aceptar cuando Correo único"));
        assert!(out.contains("#### TDD-002: Rechazar cuando no se cumple Correo único"));
    }

    #[test]
    fn counter_is_sequential_across_rules() {
        let feature = make_feature();
        let rule_a = BusinessRule::new(
            BusinessRuleId::new(),
            feature.id().clone(),
            "RN-001",
            "Regla A",
            "Desc A",
            Utc::now(),
        )
        .unwrap();
        let rule_b = BusinessRule::new(
            BusinessRuleId::new(),
            feature.id().clone(),
            "RN-002",
            "Regla B",
            "Desc B",
            Utc::now(),
        )
        .unwrap();
        let rules = [rule_a, rule_b];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("TDD-001"));
        assert!(out.contains("TDD-002"));
        assert!(out.contains("TDD-003"));
        assert!(out.contains("TDD-004"));
    }

    #[test]
    fn empty_features_returns_no_funcionalidades_notice() {
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &[]);
        assert!(out.contains("No hay funcionalidades registradas"));
    }

    #[test]
    fn feature_without_rules_marks_sin_reglas() {
        let feature = make_feature();
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &[],
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("Sin reglas de negocio definidas"));
    }

    #[test]
    fn plan_contains_tipo_unitaria() {
        let feature = make_feature();
        let rules = [make_rule(feature.id())];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("**Tipo:** Unitaria"));
    }

    #[test]
    fn plan_includes_rule_description_in_then() {
        let feature = make_feature();
        let rules = [make_rule(feature.id())];
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &rules,
        }];
        let out = TddFromRulesGenerator::generate("X", 1, Utc::now(), &inputs);
        assert!(out.contains("El sistema rechaza registros con correo duplicado"));
    }

    #[test]
    fn plan_contains_version_and_export_date() {
        let feature = make_feature();
        let inputs = vec![TddRuleInput {
            feature: &feature,
            rules: &[],
        }];
        let out = TddFromRulesGenerator::generate("X", 3, Utc::now(), &inputs);
        assert!(out.contains("**Versión:** 3"));
        assert!(out.contains("**Exportado:**"));
    }
}
