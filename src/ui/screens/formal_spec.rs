use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, pick_list, row, scrollable, text, text_input},
};

use specforge_bdd::domain::{
    enums::SchemaKind,
    formal_schema::FormalSchema,
    ids::{BusinessRuleId, ProjectId},
};

use crate::ui::{
    components::help_panel::help_panel,
    message::Message,
    theme::{CONTENT_BG, WARNING_COLOR},
};

#[derive(Debug, Clone, PartialEq)]
pub struct FormalRuleOption {
    pub id: BusinessRuleId,
    pub label: String,
}

impl std::fmt::Display for FormalRuleOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label)
    }
}

#[allow(clippy::too_many_arguments)]
pub fn formal_spec_screen<'a>(
    project_id: &'a ProjectId,
    formal_options: &'a [FormalRuleOption],
    selected_option: Option<&'a FormalRuleOption>,
    schemas: &'a [(BusinessRuleId, String, Vec<FormalSchema>)],
    schema_code: &'a str,
    schema_name: &'a str,
    schema_kind: &SchemaKind,
    schema_state: &'a str,
    schema_invariants: &'a str,
    schema_preconditions: &'a str,
    schema_postconditions: &'a str,
    schema_transitions: &'a str,
    schema_error: Option<&'a str>,
    preview: Option<&'a str>,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Especificación Formal Z").size(22);

    let guide = help_panel(
        "Especificación Formal Z — ¿Por qué usarla?",
        &[
            "La notación Z describe el estado del sistema con matemática formal.",
            "Estado / Tipos: variables que el sistema mantiene, ej. 'citasActivas : ℙ CITA'.",
            "Invariante: condición que siempre debe cumplirse, ej. '∀ c1,c2 • fechas distintas'.",
            "Operación: acción que modifica el estado, con precondiciones y poscondiciones.",
            "Solo disponible para reglas marcadas con el botón Z en la pantalla de Reglas.",
        ],
    );

    let description =
        text("Captura estados, invariantes y operaciones para reglas marcadas como formales.")
            .size(13)
            .color(iced::Color::from_rgb(0.4, 0.4, 0.45));

    // ── existing schemas list ─────────────────────────────────────────────
    let schemas_widget: Element<'a, Message> = if schemas.is_empty() {
        text("No hay reglas formales ni esquemas. Ve a Reglas y marca una regla como formal.")
            .size(13)
            .color(iced::Color::from_rgb(0.55, 0.55, 0.55))
            .into()
    } else {
        let rows: Vec<Element<'a, Message>> = schemas
            .iter()
            .flat_map(|(rule_id, rule_label, rule_schemas)| {
                let mut items: Vec<Element<'a, Message>> = vec![
                    text(format!("▸ {rule_label}"))
                        .size(14)
                        .color(iced::Color::from_rgb(0.22, 0.53, 0.90))
                        .into(),
                ];
                if rule_schemas.is_empty() {
                    items.push(
                        text("  ⚠ Sin esquemas Z definidos.")
                            .size(12)
                            .color(WARNING_COLOR)
                            .into(),
                    );
                } else {
                    for s in rule_schemas {
                        let schema_row = row![
                            text(format!(
                                "  {} — {} ({})",
                                s.code(),
                                s.name(),
                                s.schema_kind()
                            ))
                            .size(13)
                            .width(Length::Fill),
                            button(text("✕").size(11))
                                .on_press(Message::DeleteFormalSchema(
                                    s.id().clone(),
                                    rule_id.clone(),
                                    project_id.clone(),
                                ))
                                .padding([2, 6]),
                        ]
                        .spacing(6)
                        .align_y(iced::Alignment::Center);
                        items.push(schema_row.into());
                    }
                }
                items
            })
            .collect();
        scrollable(column(rows).spacing(4))
            .height(Length::Fixed(120.0))
            .into()
    };

    // ── add schema form ───────────────────────────────────────────────────
    let kinds: Vec<SchemaKind> = vec![SchemaKind::State, SchemaKind::Operation];

    let rule_picker: Element<'a, Message> = if formal_options.is_empty() {
        text("No hay reglas formales disponibles.")
            .size(13)
            .color(iced::Color::from_rgb(0.6, 0.6, 0.6))
            .into()
    } else {
        pick_list(
            formal_options.to_vec(),
            selected_option.cloned(),
            Message::SelectFormalRule,
        )
        .placeholder("Seleccionar regla formal…")
        .padding([7, 10])
        .into()
    };

    let form = column![
        text("Agregar esquema Z").size(16),
        row![
            column![text("Regla").size(13), rule_picker,]
                .spacing(4)
                .width(Length::Fill),
            column![
                text("Tipo").size(13),
                pick_list(kinds, Some(schema_kind.clone()), Message::SchemaKindChanged)
                    .padding([7, 10]),
            ]
            .spacing(4),
        ]
        .spacing(12),
        row![
            column![
                text("Código *").size(13),
                text_input("Z-001", schema_code)
                    .on_input(Message::SchemaCodeChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(100),
            ]
            .spacing(4),
            column![
                text("Nombre *").size(13),
                text_input("Ej. Sistema de reservas", schema_name)
                    .on_input(Message::SchemaNameChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12),
        row![
            column![
                text("Estado / Tipos").size(13),
                text_input("citasActivas : ℙ CITA", schema_state)
                    .on_input(Message::SchemaStateChanged)
                    .padding([7, 10])
                    .size(13)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text("Invariantes").size(13),
                text_input("∀ x : S • P(x)", schema_invariants)
                    .on_input(Message::SchemaInvariantsChanged)
                    .padding([7, 10])
                    .size(13)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12),
        row![
            column![
                text("Precondiciones").size(13),
                text_input("id ∉ dom registros", schema_preconditions)
                    .on_input(Message::SchemaPreconditionsChanged)
                    .padding([7, 10])
                    .size(13)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text("Poscondiciones").size(13),
                text_input("registros' = registros ∪ {id}", schema_postconditions)
                    .on_input(Message::SchemaPostconditionsChanged)
                    .padding([7, 10])
                    .size(13)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12),
        column![
            text("Transiciones (opcional)").size(13),
            text_input("Draft → Active → Closed", schema_transitions)
                .on_input(Message::SchemaTransitionsChanged)
                .padding([7, 10])
                .size(13),
        ]
        .spacing(4),
    ]
    .spacing(10);

    let error_widget: Element<'a, Message> = match schema_error {
        Some(msg) => text(msg)
            .size(13)
            .color(iced::Color::from_rgb(0.85, 0.2, 0.2))
            .into(),
        None => text("").size(13).into(),
    };

    let add_btn = button(text("+ Agregar esquema Z").size(14))
        .on_press(Message::CreateFormalSchema)
        .padding([8, 20]);

    // ── preview & export ──────────────────────────────────────────────────
    let generate_btn = button(text("Generar vista previa Z").size(14))
        .on_press(Message::GenerateFormalZ(project_id.clone()))
        .padding([8, 20]);

    let preview_widget: Element<'a, Message> = match preview {
        Some(content) => scrollable(
            container(text(content).size(12).font(iced::Font::MONOSPACE))
                .padding(12)
                .style(|_| iced::widget::container::Style {
                    background: Some(Background::Color(iced::Color::from_rgb(0.95, 0.95, 0.92))),
                    border: Border {
                        radius: 6.0.into(),
                        width: 1.0,
                        color: iced::Color::from_rgb(0.8, 0.8, 0.75),
                    },
                    ..Default::default()
                }),
        )
        .height(Length::Fixed(240.0))
        .into(),
        None => text("Presiona el botón para generar la vista previa.")
            .size(13)
            .color(iced::Color::from_rgb(0.55, 0.55, 0.55))
            .into(),
    };

    let export_btn = {
        let b = button(text("Exportar ESPECIFICACION_FORMAL_Z.md").size(14)).padding([8, 20]);
        if preview.is_some() {
            b.on_press(Message::ExportFormalZ)
        } else {
            b
        }
    };

    let result_widget: Element<'a, Message> = match export_result {
        Some(msg) => {
            let color = if msg.starts_with("Error") {
                iced::Color::from_rgb(0.85, 0.2, 0.2)
            } else {
                iced::Color::from_rgb(0.2, 0.6, 0.3)
            };
            text(msg).size(13).color(color).into()
        }
        None => text("").size(13).into(),
    };

    let nav = row![
        button(text("← Plan TDD").size(13))
            .on_press(Message::GoToTddPlan(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        description,
        schemas_widget,
        form,
        error_widget,
        add_btn,
        generate_btn,
        preview_widget,
        export_btn,
        result_widget,
        nav
    ]
    .spacing(20)
    .padding(32)
    .max_width(860);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(CONTENT_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}
