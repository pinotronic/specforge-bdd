use crate::generation::export_data::ProjectExportData;

pub struct ReadmeGenerator;

impl ReadmeGenerator {
    pub fn generate(data: &ProjectExportData) -> String {
        let p = &data.project;
        let mut out = String::new();

        out.push_str(&format!("# {}\n\n", p.name()));
        out.push_str("> Documentación generada por **SpecForge BDD** — no editar manualmente.\n\n");

        if !p.description().is_empty() {
            out.push_str(&format!("## Descripción\n\n{}\n\n", p.description()));
        }
        if !p.objective().is_empty() {
            out.push_str(&format!("## Objetivo\n\n{}\n\n", p.objective()));
        }
        if !p.scope().is_empty() {
            out.push_str(&format!("## Alcance\n\n{}\n\n", p.scope()));
        }
        if !p.exclusions().is_empty() {
            out.push_str(&format!("## Exclusiones\n\n{}\n\n", p.exclusions()));
        }

        out.push_str("---\n\n## Documentos incluidos\n\n");
        out.push_str("| Archivo | Contenido |\n|---|---|\n");
        out.push_str("| `ESPECIFICACION_REQUISITOS.md` | Requisitos funcionales, actores y reglas de negocio |\n");
        out.push_str(
            "| `ESPECIFICACION_BDD.md` | Escenarios Gherkin organizados por funcionalidad |\n",
        );
        out.push_str("| `PLAN_TDD.md` | Plan de pruebas derivado de los escenarios |\n");
        out.push_str("| `MATRIZ_TRAZABILIDAD.md` | Relaciones entre requisitos, reglas, escenarios y pruebas |\n");
        out.push_str("| `proyecto.json` | Respaldo completo del proyecto en formato JSON |\n");
        out.push_str("| `features/` | Archivos `.feature` listos para herramientas BDD |\n\n");

        out.push_str("---\n\n");
        out.push_str(&format!(
            "_Exportado el {} — Versión {}_\n",
            data.exported_at.format("%Y-%m-%d"),
            p.version()
        ));

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{enums::SpecificationLevel, ids::ProjectId, project::Project};
    use crate::generation::export_data::{FeatureExportData, RuleExportData};
    use chrono::Utc;

    fn make_data() -> ProjectExportData {
        let now = Utc::now();
        let mut project = Project::new(
            ProjectId::new(),
            "Inventario",
            SpecificationLevel::Basic,
            now,
        )
        .unwrap();
        project.update_objective("Controlar el stock de productos", now);
        project.update_scope("Sólo productos terminados", now);
        ProjectExportData {
            project,
            actors: vec![],
            features: vec![FeatureExportData {
                feature: crate::domain::feature::Feature::new(
                    crate::domain::ids::FeatureId::new(),
                    ProjectId::new(),
                    "FUN-001",
                    "Alta de producto",
                    now,
                )
                .unwrap(),
                rules: vec![RuleExportData {
                    rule: crate::domain::business_rule::BusinessRule::new(
                        crate::domain::ids::BusinessRuleId::new(),
                        crate::domain::ids::FeatureId::new(),
                        "RN-001",
                        "Código único",
                        "No se permiten códigos duplicados",
                        now,
                    )
                    .unwrap(),
                    examples: vec![],
                    scenarios: vec![],
                }],
            }],
            exported_at: now,
        }
    }

    #[test]
    fn readme_starts_with_project_name() {
        let out = ReadmeGenerator::generate(&make_data());
        assert!(out.starts_with("# Inventario\n"));
    }

    #[test]
    fn readme_lists_export_documents() {
        let out = ReadmeGenerator::generate(&make_data());
        assert!(out.contains("ESPECIFICACION_REQUISITOS.md"));
        assert!(out.contains("ESPECIFICACION_BDD.md"));
        assert!(out.contains("PLAN_TDD.md"));
        assert!(out.contains("proyecto.json"));
        assert!(out.contains("features/"));
    }

    #[test]
    fn readme_contains_objective_when_set() {
        let out = ReadmeGenerator::generate(&make_data());
        assert!(out.contains("Controlar el stock de productos"));
    }
}
