use crate::generation::export_data::ProjectExportData;

pub struct RequirementsMarkdownGenerator;

impl RequirementsMarkdownGenerator {
    pub fn generate(data: &ProjectExportData) -> String {
        let mut out = String::new();
        let p = &data.project;

        out.push_str(&format!(
            "# Especificación de Requisitos — {}\n\n",
            p.name()
        ));
        out.push_str(&format!(
            "**Versión:** {}  \n**Exportado:** {}  \n**Nivel:** {}  \n\n---\n\n",
            p.version(),
            data.exported_at.format("%Y-%m-%d %H:%M UTC"),
            p.specification_level(),
        ));

        out.push_str("## Información del proyecto\n\n");
        out.push_str("| Campo | Valor |\n|---|---|\n");
        out.push_str(&format!("| Nombre | {} |\n", p.name()));
        if !p.objective().is_empty() {
            out.push_str(&format!("| Objetivo | {} |\n", p.objective()));
        }
        if !p.scope().is_empty() {
            out.push_str(&format!("| Alcance | {} |\n", p.scope()));
        }
        if !p.exclusions().is_empty() {
            out.push_str(&format!("| Exclusiones | {} |\n", p.exclusions()));
        }
        out.push('\n');

        if !data.actors.is_empty() {
            out.push_str("---\n\n## Actores\n\n");
            out.push_str("| Nombre | Tipo | Descripción |\n|---|---|---|\n");
            for actor in &data.actors {
                out.push_str(&format!(
                    "| {} | {} | {} |\n",
                    actor.name(),
                    actor.kind(),
                    actor.description()
                ));
            }
            out.push('\n');
        }

        if !data.features.is_empty() {
            out.push_str("---\n\n## Requisitos funcionales\n\n");
            for feat_data in &data.features {
                let f = &feat_data.feature;
                out.push_str(&format!(
                    "### {}: {}\n\n**Estado:** {}  \n",
                    f.code(),
                    f.title(),
                    f.status(),
                ));
                if !f.description().is_empty() {
                    out.push_str(&format!("**Descripción:** {}  \n", f.description()));
                }
                if !f.expected_result().is_empty() {
                    out.push_str(&format!(
                        "**Resultado esperado:** {}  \n",
                        f.expected_result()
                    ));
                }
                out.push('\n');

                if !feat_data.rules.is_empty() {
                    out.push_str("#### Reglas de negocio\n\n");
                    for rd in &feat_data.rules {
                        let r = &rd.rule;
                        let formal = if r.is_formal_required() {
                            " _(formal)_"
                        } else {
                            ""
                        };
                        out.push_str(&format!(
                            "- **{}:** {}{} — {}\n",
                            r.code(),
                            r.title(),
                            formal,
                            r.description()
                        ));
                    }
                    out.push('\n');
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
        actor::Actor,
        business_rule::BusinessRule,
        enums::{ActorKind, SpecificationLevel},
        feature::Feature,
        ids::{ActorId, BusinessRuleId, FeatureId, ProjectId},
        project::Project,
    };
    use crate::generation::export_data::{FeatureExportData, RuleExportData};
    use chrono::Utc;

    fn make_data() -> ProjectExportData {
        let now = Utc::now();
        let project_id = ProjectId::new();
        let feature_id = FeatureId::new();

        let mut project = Project::new(
            project_id.clone(),
            "Agenda médica",
            SpecificationLevel::Basic,
            now,
        )
        .unwrap();
        project.update_objective("Gestionar citas médicas", now);

        let actor = Actor::new(
            ActorId::new(),
            project_id.clone(),
            "Recepcionista",
            ActorKind::Person,
            now,
        )
        .unwrap();

        let feature = Feature::new(
            feature_id.clone(),
            project_id.clone(),
            "FUN-001",
            "Registro de técnicos",
            now,
        )
        .unwrap();

        let rule = BusinessRule::new(
            BusinessRuleId::new(),
            feature_id.clone(),
            "RN-001",
            "El correo debe ser único",
            "El sistema rechaza correos duplicados",
            now,
        )
        .unwrap();

        ProjectExportData {
            project,
            actors: vec![actor],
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
    fn document_starts_with_project_name() {
        let output = RequirementsMarkdownGenerator::generate(&make_data());
        assert!(output.starts_with("# Especificación de Requisitos — Agenda médica"));
    }

    #[test]
    fn document_contains_actors() {
        let output = RequirementsMarkdownGenerator::generate(&make_data());
        assert!(output.contains("Recepcionista"));
        assert!(output.contains("## Actores"));
    }

    #[test]
    fn document_contains_feature() {
        let output = RequirementsMarkdownGenerator::generate(&make_data());
        assert!(output.contains("FUN-001"));
        assert!(output.contains("Registro de técnicos"));
    }

    #[test]
    fn document_contains_business_rule() {
        let output = RequirementsMarkdownGenerator::generate(&make_data());
        assert!(output.contains("RN-001"));
        assert!(output.contains("El correo debe ser único"));
    }
}
