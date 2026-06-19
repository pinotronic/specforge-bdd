use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, text},
};

use specforge_bdd::domain::{
    actor::Actor, business_rule::BusinessRule, feature::Feature, ids::ProjectId,
    nf_requirement::NfRequirement, risk_item::RiskItem,
};

use crate::ui::{
    components::help_panel::help_panel,
    message::Message,
    theme::{CONTENT_BG, MUTED_COLOR},
};

#[allow(clippy::too_many_arguments)]
pub fn validation_checklist_screen<'a>(
    project_id: &'a ProjectId,
    actors: &'a [Actor],
    features: &'a [Feature],
    rules: &'a [BusinessRule],
    nf_reqs: &'a [NfRequirement],
    risk_items: &'a [RiskItem],
    has_scenarios: bool,
    has_tdd: bool,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Validación").size(22);

    let guide = help_panel(
        "Etapa de validación",
        &[
            "Verifica que el proyecto cumple con todos los criterios de completitud.",
            "• Todos los actores deben tener funcionalidades asociadas",
            "• Cada funcionalidad debe tener al menos una regla de negocio",
            "• Cada regla debe tener escenarios BDD definidos",
            "• Debe existir un plan TDD para las pruebas",
            "• Los RNF y riesgos deben estar documentados",
        ],
    );

    let check = |ok: bool, label: &str| -> String {
        if ok {
            format!("✓ {label}")
        } else {
            format!("✗ {label}")
        }
    };

    let has_actors = !actors.is_empty();
    let has_features = !features.is_empty();
    let has_rules = !rules.is_empty();
    let has_nf = !nf_reqs.is_empty();
    let has_risks = !risk_items.is_empty();

    let checklist_items: Vec<(bool, String)> = vec![
        (
            has_actors,
            format!(
                "Cobertura de actores — {} actor(es) definido(s)",
                actors.len()
            ),
        ),
        (
            has_features,
            format!(
                "Cobertura de funcionalidades — {} funcionalidad(es) definida(s)",
                features.len()
            ),
        ),
        (
            has_rules,
            format!("Reglas de negocio — {} regla(s) definida(s)", rules.len()),
        ),
        (
            has_scenarios,
            "Escenarios BDD — generados al menos una vez".to_owned(),
        ),
        (has_tdd, "Plan TDD — generado al menos una vez".to_owned()),
        (
            has_nf,
            format!(
                "Requisitos no funcionales — {} RNF definido(s)",
                nf_reqs.len()
            ),
        ),
        (
            has_risks,
            format!(
                "Gestión de riesgos — {} riesgo(s) identificado(s)",
                risk_items.len()
            ),
        ),
    ];

    let passed = checklist_items.iter().filter(|(ok, _)| *ok).count();
    let total = checklist_items.len();

    let summary = text(format!("Estado: {passed}/{total} criterios cumplidos")).size(15);

    let checklist_widgets: Vec<Element<'a, Message>> = checklist_items
        .into_iter()
        .map(|(ok, label)| {
            let color = if ok {
                iced::Color::from_rgb(0.1, 0.6, 0.1)
            } else {
                iced::Color::from_rgb(0.8, 0.1, 0.1)
            };
            text(check(ok, &label)).size(14).color(color).into()
        })
        .collect();

    let checklist_col = column(checklist_widgets).spacing(8);

    let export_btn = button(text("Exportar informe de validación").size(13))
        .on_press(Message::ExportValidation)
        .padding([6, 16]);

    let export_widget: Element<'a, Message> = match export_result {
        Some(msg) => text(msg).size(13).color(MUTED_COLOR).into(),
        None => text("").size(13).into(),
    };

    let nav = row![
        button(text("← Tareas").size(13))
            .on_press(Message::GoToTasks(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Auditoría").size(13))
            .on_press(Message::GoToAudit(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        summary,
        checklist_col,
        export_btn,
        export_widget,
        nav,
    ]
    .spacing(20)
    .padding(32)
    .max_width(700);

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
