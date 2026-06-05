use std::path::PathBuf;

use crate::{
    domain::scenario::Scenario,
    generation::{export_data::ProjectExportData, utils::normalize_filename},
    ports::export_service::VirtualFile,
};

pub struct RuleInput {
    pub title: String,
    pub scenarios: Vec<Scenario>,
}

pub struct FeatureFileInput {
    pub language: String,
    pub feature_title: String,
    pub rules: Vec<RuleInput>,
}

pub struct FeatureFileGenerator;

impl FeatureFileGenerator {
    pub fn generate(input: &FeatureFileInput) -> String {
        let mut out = String::new();

        out.push_str(&format!("# language: {}\n", input.language));
        out.push('\n');
        out.push_str(&format!("Característica: {}\n", input.feature_title));

        for rule in &input.rules {
            out.push('\n');
            out.push_str(&format!("  Regla: {}\n", rule.title));

            for scenario in &rule.scenarios {
                out.push('\n');
                out.push_str(&format!("    Escenario: {}\n", scenario.title()));
                for step in scenario.given_steps() {
                    out.push_str(&format!(
                        "      {} {}\n",
                        step.keyword().in_spanish(),
                        step.text()
                    ));
                }
                for step in scenario.when_steps() {
                    out.push_str(&format!(
                        "      {} {}\n",
                        step.keyword().in_spanish(),
                        step.text()
                    ));
                }
                for step in scenario.then_steps() {
                    out.push_str(&format!(
                        "      {} {}\n",
                        step.keyword().in_spanish(),
                        step.text()
                    ));
                }
            }
        }

        out
    }

    /// Generates one VirtualFile per Feature in the export data.
    pub fn generate_all_features(data: &ProjectExportData) -> Vec<VirtualFile> {
        data.features
            .iter()
            .map(|feat_data| {
                let input = FeatureFileInput {
                    language: "es".to_owned(),
                    feature_title: feat_data.feature.title().to_owned(),
                    rules: feat_data
                        .rules
                        .iter()
                        .map(|rd| RuleInput {
                            title: rd.rule.title().to_owned(),
                            scenarios: rd.scenarios.clone(),
                        })
                        .collect(),
                };
                let content = Self::generate(&input);
                let filename = format!("{}.feature", normalize_filename(feat_data.feature.code()));
                VirtualFile::new(PathBuf::from("features").join(filename), content)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        enums::ScenarioKind,
        ids::{BusinessRuleId, ScenarioId},
        scenario::Scenario,
    };
    use chrono::Utc;

    fn now() -> chrono::DateTime<Utc> {
        Utc::now()
    }

    fn make_happy_path_scenario() -> Scenario {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-001",
            "Registrar técnico con datos válidos",
            ScenarioKind::Acceptance,
            now(),
        )
        .unwrap();
        s.add_given_step("que no existe ningún técnico con el correo dado", now())
            .unwrap();
        s.add_when_step("se registra un técnico con correo válido", now())
            .unwrap();
        s.add_then_step("el técnico queda registrado en el sistema", now())
            .unwrap();
        s
    }

    fn make_error_scenario() -> Scenario {
        let mut s = Scenario::new(
            ScenarioId::new(),
            BusinessRuleId::new(),
            "ESC-002",
            "Rechazar registro con correo duplicado",
            ScenarioKind::Error,
            now(),
        )
        .unwrap();
        s.add_given_step("que ya existe un técnico con el correo dado", now())
            .unwrap();
        s.add_when_step(
            "se intenta registrar otro técnico con el mismo correo",
            now(),
        )
        .unwrap();
        s.add_then_step("el sistema rechaza el registro", now())
            .unwrap();
        s.add_then_step("muestra el mensaje \"El correo ya está registrado\"", now())
            .unwrap();
        s
    }

    #[test]
    fn feature_file_starts_with_language_header() {
        let input = FeatureFileInput {
            language: "es".to_owned(),
            feature_title: "Registro de técnicos".to_owned(),
            rules: vec![],
        };
        let output = FeatureFileGenerator::generate(&input);
        assert!(output.starts_with("# language: es\n"));
    }

    #[test]
    fn feature_file_contains_feature_title() {
        let input = FeatureFileInput {
            language: "es".to_owned(),
            feature_title: "Registro de técnicos".to_owned(),
            rules: vec![],
        };
        let output = FeatureFileGenerator::generate(&input);
        assert!(output.contains("Característica: Registro de técnicos"));
    }

    #[test]
    fn generates_happy_path_scenario() {
        let input = FeatureFileInput {
            language: "es".to_owned(),
            feature_title: "Registro de técnicos".to_owned(),
            rules: vec![RuleInput {
                title: "El correo debe ser único".to_owned(),
                scenarios: vec![make_happy_path_scenario()],
            }],
        };
        let output = FeatureFileGenerator::generate(&input);
        assert!(output.contains("Escenario: Registrar técnico con datos válidos"));
        assert!(output.contains("Dado que no existe ningún técnico con el correo dado"));
        assert!(output.contains("Cuando se registra un técnico con correo válido"));
        assert!(output.contains("Entonces el técnico queda registrado en el sistema"));
    }

    #[test]
    fn generates_error_scenario_with_and_connector() {
        let input = FeatureFileInput {
            language: "es".to_owned(),
            feature_title: "Registro de técnicos".to_owned(),
            rules: vec![RuleInput {
                title: "El correo debe ser único".to_owned(),
                scenarios: vec![make_error_scenario()],
            }],
        };
        let output = FeatureFileGenerator::generate(&input);
        assert!(output.contains("Escenario: Rechazar registro con correo duplicado"));
        assert!(output.contains("Entonces el sistema rechaza el registro"));
        assert!(output.contains("Y muestra el mensaje"));
    }

    #[test]
    fn generates_rule_block() {
        let input = FeatureFileInput {
            language: "es".to_owned(),
            feature_title: "Agenda médica".to_owned(),
            rules: vec![RuleInput {
                title: "Un horario solo puede tener una cita activa".to_owned(),
                scenarios: vec![],
            }],
        };
        let output = FeatureFileGenerator::generate(&input);
        assert!(output.contains("Regla: Un horario solo puede tener una cita activa"));
    }
}
