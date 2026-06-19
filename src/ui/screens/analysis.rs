use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, pick_list, row, scrollable, text, text_input},
};

use specforge_bdd::domain::{
    enums::{NfCategory, RiskLevel, TaskPriority},
    ids::ProjectId,
    nf_requirement::NfRequirement,
    risk_item::RiskItem,
};

use crate::ui::{
    components::{empty_state::empty_state, help_panel::help_panel},
    message::Message,
    theme::{CONTENT_BG, ERROR_COLOR},
};

#[allow(clippy::too_many_arguments)]
pub fn analysis_screen<'a>(
    project_id: &'a ProjectId,
    nf_reqs: &'a [NfRequirement],
    nf_desc: &'a str,
    nf_category: &NfCategory,
    nf_criteria: &'a str,
    nf_priority: &TaskPriority,
    nf_error: Option<&'a str>,
    risk_items: &'a [RiskItem],
    risk_desc: &'a str,
    risk_prob: &RiskLevel,
    risk_impact: &RiskLevel,
    risk_mitigation: &'a str,
    risk_error: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Análisis").size(22);

    let guide = help_panel(
        "Etapa de análisis",
        &[
            "Define los requisitos no funcionales (RNF) y los riesgos del proyecto.",
            "• RNF: Rendimiento, Seguridad, Usabilidad, Fiabilidad, Escalabilidad, Mantenibilidad",
            "• Riesgos: Identifica amenazas con su probabilidad e impacto",
            "• Cada riesgo debe tener una estrategia de mitigación",
        ],
    );

    // NF Requirements section
    let nf_heading = text("Requisitos No Funcionales").size(18);

    let nf_list: Element<'a, Message> = if nf_reqs.is_empty() {
        empty_state(
            "No hay RNF registrados.",
            "Agrega el primero con el formulario.",
        )
    } else {
        let rows: Vec<Element<'a, Message>> = nf_reqs
            .iter()
            .map(|r| {
                let label = format!("[{}] {} — {}", r.category(), r.priority(), r.description());
                row![
                    text(label).size(13).width(Length::Fill),
                    button(text("✕").size(12))
                        .on_press(Message::DeleteNfReq(r.id().clone(), project_id.clone()))
                        .padding([3, 8]),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
                .into()
            })
            .collect();
        scrollable(column(rows).spacing(6))
            .height(Length::Fixed(150.0))
            .into()
    };

    let categories: Vec<NfCategory> = vec![
        NfCategory::Performance,
        NfCategory::Security,
        NfCategory::Usability,
        NfCategory::Reliability,
        NfCategory::Scalability,
        NfCategory::Maintainability,
    ];
    let priorities: Vec<TaskPriority> = vec![
        TaskPriority::Critical,
        TaskPriority::High,
        TaskPriority::Medium,
        TaskPriority::Low,
    ];

    let nf_form = column![
        text("Nuevo RNF").size(15),
        row![
            column![
                text("Categoría").size(13),
                pick_list(
                    categories,
                    Some(nf_category.clone()),
                    Message::NfCategoryChanged
                )
                .padding([7, 10]),
            ]
            .spacing(4),
            column![
                text("Prioridad").size(13),
                pick_list(
                    priorities.clone(),
                    Some(nf_priority.clone()),
                    Message::NfPriorityChanged
                )
                .padding([7, 10]),
            ]
            .spacing(4),
        ]
        .spacing(12),
        column![
            text("Descripción *").size(13),
            text_input(
                "Ej. El sistema debe responder en menos de 2 segundos",
                nf_desc
            )
            .on_input(Message::NfDescChanged)
            .padding([7, 10])
            .size(14),
        ]
        .spacing(4),
        column![
            text("Criterio de aceptación").size(13),
            text_input(
                "Ej. 95% de peticiones bajo 2s en pruebas de carga",
                nf_criteria
            )
            .on_input(Message::NfCriteriaChanged)
            .padding([7, 10])
            .size(14),
        ]
        .spacing(4),
    ]
    .spacing(8);

    let nf_error_widget: Element<'a, Message> = match nf_error {
        Some(msg) => text(msg).size(13).color(ERROR_COLOR).into(),
        None => text("").size(13).into(),
    };

    let nf_add_btn = button(text("+ Agregar RNF").size(14))
        .on_press(Message::CreateNfReq(project_id.clone()))
        .padding([8, 20]);

    // Risks section
    let risk_heading = text("Gestión de Riesgos").size(18);

    let risk_list: Element<'a, Message> = if risk_items.is_empty() {
        empty_state(
            "No hay riesgos registrados.",
            "Identifica los primeros riesgos del proyecto.",
        )
    } else {
        let rows: Vec<Element<'a, Message>> = risk_items
            .iter()
            .map(|r| {
                let score = r.risk_score();
                let label = format!(
                    "[P:{} I:{} Score:{}] {}",
                    r.probability(),
                    r.impact(),
                    score,
                    r.description()
                );
                row![
                    text(label).size(13).width(Length::Fill),
                    button(text("✕").size(12))
                        .on_press(Message::DeleteRiskItem(r.id().clone(), project_id.clone()))
                        .padding([3, 8]),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
                .into()
            })
            .collect();
        scrollable(column(rows).spacing(6))
            .height(Length::Fixed(150.0))
            .into()
    };

    let levels: Vec<RiskLevel> = vec![
        RiskLevel::Low,
        RiskLevel::Medium,
        RiskLevel::High,
        RiskLevel::Critical,
    ];

    let risk_form = column![
        text("Nuevo riesgo").size(15),
        column![
            text("Descripción *").size(13),
            text_input("Ej. Falta de experiencia con tecnología X", risk_desc)
                .on_input(Message::RiskDescChanged)
                .padding([7, 10])
                .size(14),
        ]
        .spacing(4),
        row![
            column![
                text("Probabilidad").size(13),
                pick_list(
                    levels.clone(),
                    Some(risk_prob.clone()),
                    Message::RiskProbChanged
                )
                .padding([7, 10]),
            ]
            .spacing(4),
            column![
                text("Impacto").size(13),
                pick_list(
                    levels.clone(),
                    Some(risk_impact.clone()),
                    Message::RiskImpactChanged
                )
                .padding([7, 10]),
            ]
            .spacing(4),
        ]
        .spacing(12),
        column![
            text("Mitigación").size(13),
            text_input(
                "Ej. Realizar capacitación antes del sprint 2",
                risk_mitigation
            )
            .on_input(Message::RiskMitigationChanged)
            .padding([7, 10])
            .size(14),
        ]
        .spacing(4),
    ]
    .spacing(8);

    let risk_error_widget: Element<'a, Message> = match risk_error {
        Some(msg) => text(msg).size(13).color(ERROR_COLOR).into(),
        None => text("").size(13).into(),
    };

    let risk_add_btn = button(text("+ Agregar riesgo").size(14))
        .on_press(Message::CreateRiskItem(project_id.clone()))
        .padding([8, 20]);

    let nav = row![
        button(text("← Actores").size(13))
            .on_press(Message::GoToActors(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Diseño").size(13))
            .on_press(Message::GoToDesign(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        nf_heading,
        nf_list,
        nf_form,
        nf_error_widget,
        nf_add_btn,
        risk_heading,
        risk_list,
        risk_form,
        risk_error_widget,
        risk_add_btn,
        nav,
    ]
    .spacing(16)
    .padding(32)
    .max_width(700);

    container(scrollable(content))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(CONTENT_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}
