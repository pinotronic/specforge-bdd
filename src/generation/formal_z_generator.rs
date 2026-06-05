use chrono::{DateTime, Utc};

use crate::domain::formal_schema::FormalSchema;

pub struct FormalZRuleInput<'a> {
    pub feature_code: &'a str,
    pub feature_title: &'a str,
    pub rule_code: &'a str,
    pub rule_title: &'a str,
    pub schemas: &'a [FormalSchema],
}

pub struct FormalZGenerator;

impl FormalZGenerator {
    pub fn generate(
        project_name: &str,
        project_version: u32,
        exported_at: DateTime<Utc>,
        inputs: &[FormalZRuleInput<'_>],
    ) -> String {
        let mut out = String::new();

        out.push_str(&format!("# Especificación Formal Z — {project_name}\n\n"));
        out.push_str(&format!(
            "**Versión:** {}  \n**Exportado:** {}  \n\n---\n\n",
            project_version,
            exported_at.format("%Y-%m-%d %H:%M UTC"),
        ));

        if inputs.is_empty() {
            out.push_str("_No hay reglas formales definidas en este proyecto._\n");
            return out;
        }

        for input in inputs {
            out.push_str(&format!(
                "## Funcionalidad: {} — {}\n\n",
                input.feature_code, input.feature_title
            ));
            out.push_str(&format!(
                "### Regla {} — {}\n\n",
                input.rule_code, input.rule_title
            ));

            if input.schemas.is_empty() {
                out.push_str("_Sin esquemas Z definidos._\n\n");
                out.push_str("---\n\n");
                continue;
            }

            for schema in input.schemas {
                out.push_str(&format!(
                    "#### {}: {} ({})\n\n",
                    schema.code(),
                    schema.name(),
                    schema.schema_kind(),
                ));

                let state_def = if schema.state_definition().is_empty() {
                    "_No definido_"
                } else {
                    schema.state_definition()
                };
                out.push_str(&format!("**Definición de estado:**\n{state_def}\n\n"));

                let inv = if schema.invariants().is_empty() {
                    "_No definido_"
                } else {
                    schema.invariants()
                };
                out.push_str(&format!("**Invariantes:**\n{inv}\n\n"));

                let pre = if schema.preconditions().is_empty() {
                    "_No definido_"
                } else {
                    schema.preconditions()
                };
                out.push_str(&format!("**Precondiciones:**\n{pre}\n\n"));

                let post = if schema.postconditions().is_empty() {
                    "_No definido_"
                } else {
                    schema.postconditions()
                };
                out.push_str(&format!("**Poscondiciones:**\n{post}\n\n"));

                let trans = if schema.transitions().is_empty() {
                    "_No definido_"
                } else {
                    schema.transitions()
                };
                out.push_str(&format!("**Transiciones:**\n{trans}\n\n"));

                out.push_str("---\n\n");
            }
        }

        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        enums::SchemaKind,
        ids::{BusinessRuleId, FormalSchemaId},
    };
    use chrono::Utc;

    fn now() -> DateTime<Utc> {
        Utc::now()
    }

    fn make_state_schema() -> FormalSchema {
        FormalSchema::new(
            FormalSchemaId::new(),
            BusinessRuleId::new(),
            "ES-001",
            "Estado del pedido",
            SchemaKind::State,
            now(),
        )
        .unwrap()
    }

    fn make_operation_schema() -> FormalSchema {
        FormalSchema::new(
            FormalSchemaId::new(),
            BusinessRuleId::new(),
            "OP-001",
            "Confirmar pedido",
            SchemaKind::Operation,
            now(),
        )
        .unwrap()
    }

    fn make_inputs_with_schema(schemas: &[FormalSchema]) -> Vec<FormalZRuleInput<'_>> {
        vec![FormalZRuleInput {
            feature_code: "FUN-001",
            feature_title: "Gestión de pedidos",
            rule_code: "RN-001",
            rule_title: "El pedido debe tener monto positivo",
            schemas,
        }]
    }

    #[test]
    fn generates_heading() {
        let out = FormalZGenerator::generate("Proyecto Test", 1, now(), &[]);
        assert!(out.starts_with("# Especificación Formal Z — Proyecto Test"));
    }

    #[test]
    fn empty_inputs_shows_no_formal_rules_message() {
        let out = FormalZGenerator::generate("Test", 1, now(), &[]);
        assert!(out.contains("No hay reglas formales"));
    }

    #[test]
    fn contains_feature_section() {
        let schema = make_state_schema();
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("## Funcionalidad: FUN-001 — Gestión de pedidos"));
    }

    #[test]
    fn contains_rule_section() {
        let schema = make_state_schema();
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("### Regla RN-001 — El pedido debe tener monto positivo"));
    }

    #[test]
    fn contains_schema_section() {
        let schema = make_state_schema();
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("#### ES-001: Estado del pedido"));
    }

    #[test]
    fn schema_kind_state_displays_as_estado() {
        let schema = make_state_schema();
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("(Estado)"));
    }

    #[test]
    fn schema_kind_operation_displays_as_operacion() {
        let schema = make_operation_schema();
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("(Operación)"));
    }

    #[test]
    fn rule_without_schemas_shows_sin_esquemas() {
        let inputs = make_inputs_with_schema(&[]);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("Sin esquemas Z definidos"));
    }

    #[test]
    fn state_definition_appears_in_output() {
        let mut schema = make_state_schema();
        schema.set_state_definition("Pedido = { id: Id; monto: Nat }", now());
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("Pedido = { id: Id; monto: Nat }"));
    }

    #[test]
    fn invariants_appear_in_output() {
        let mut schema = make_state_schema();
        schema.set_invariants("monto > 0", now());
        let schemas = [schema];
        let inputs = make_inputs_with_schema(&schemas);
        let out = FormalZGenerator::generate("Test", 1, now(), &inputs);
        assert!(out.contains("monto > 0"));
    }
}
