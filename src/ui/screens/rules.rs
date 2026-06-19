use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, scrollable, text, text_input},
};

use specforge_bdd::domain::{
    business_rule::BusinessRule,
    feature::Feature,
    ids::{FeatureId, ProjectId},
};

use crate::ui::{
    components::{empty_state::empty_state, help_panel::help_panel},
    message::Message,
    theme::{CONTENT_BG, ERROR_COLOR, HINT_COLOR},
};

pub struct RuleAiState<'a> {
    pub loading: bool,
    pub configured: bool,
    pub suggestion: Option<&'a crate::ui::app_state::RuleImprovementSuggestion>,
    pub error: Option<&'a str>,
}

#[allow(clippy::too_many_arguments)]
pub fn rules_screen<'a>(
    project_id: &'a ProjectId,
    feature_id: &'a FeatureId,
    feature: Option<&'a Feature>,
    rules: &'a [BusinessRule],
    code: &'a str,
    rule_title: &'a str,
    description: &'a str,
    error: Option<&'a str>,
    ai: RuleAiState<'a>,
) -> Element<'a, Message> {
    let feature_label = feature
        .map(|f| format!("Reglas de negocio — {} ({})", f.title(), f.code()))
        .unwrap_or_else(|| "Reglas de negocio".to_owned());

    let heading = text(feature_label).size(22);

    let guide = help_panel(
        "Paso 4 de 6 — ¿Qué es una regla de negocio?",
        &[
            "Una regla impone una restricción o condición que el sistema debe cumplir.",
            "Código: ej. RN-001. Título: ej. 'El correo del técnico debe ser único'.",
            "Botón Z: marca la regla como formal para agregarle un esquema Z después.",
            "Las reglas son la base de los escenarios Gherkin y el plan TDD.",
            "✨ 'Mejorar' reescribe título y descripción con IA; 'Revisar ambigüedad' detecta términos vagos como 'correctamente'.",
        ],
    );

    let rule_list: Element<'a, Message> = if rules.is_empty() {
        empty_state(
            "No hay reglas de negocio registradas.",
            "Agrega reglas. Usa el botón Z para marcarlas como formales.",
        )
    } else {
        let rows: Vec<Element<'a, Message>> = rules
            .iter()
            .map(|r| {
                let formal_label = if r.is_formal_required() { "Z ✓" } else { "Z" };
                let formal_color = if r.is_formal_required() {
                    iced::Color::from_rgb(0.15, 0.55, 0.85)
                } else {
                    iced::Color::from_rgb(0.6, 0.6, 0.65)
                };
                row![
                    column![
                        text(format!("{}: {}", r.code(), r.title())).size(14),
                        text(r.description())
                            .size(12)
                            .color(iced::Color::from_rgb(0.45, 0.45, 0.5)),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    button(text(formal_label).size(11).color(formal_color))
                        .on_press(Message::ToggleRuleFormal(
                            r.id().clone(),
                            feature_id.clone(),
                            project_id.clone(),
                        ))
                        .padding([3, 8]),
                    button(text("✕").size(12))
                        .on_press(Message::DeleteRule(
                            r.id().clone(),
                            feature_id.clone(),
                            project_id.clone(),
                        ))
                        .padding([3, 8]),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
                .into()
            })
            .collect();
        scrollable(column(rows).spacing(8)).into()
    };

    let ai_button_label = if ai.loading {
        "✨ Mejorando…"
    } else {
        "✨ Mejorar"
    };
    let ai_disabled = ai.loading || !ai.configured;
    let ai_button = button(text(ai_button_label).size(13))
        .on_press_maybe(if ai_disabled {
            None
        } else {
            Some(Message::AiSuggestRuleImprovement(
                project_id.clone(),
                feature_id.clone(),
            ))
        })
        .padding([7, 12]);

    let form = column![
        text("Nueva regla").size(16),
        row![
            column![
                text("Código *").size(13),
                text_input("Ej. RN-001", code)
                    .on_input(Message::RuleCodeChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(120),
            ]
            .spacing(4),
            column![
                text("Título *").size(13),
                text_input("Ej. El correo debe ser único", rule_title)
                    .on_input(Message::RuleTitleChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12),
        column![
            row![
                text("Descripción *").size(13),
                iced::widget::Space::new().width(Length::Fill),
            ],
            row![
                text_input("Explica cuándo se aplica la regla…", description)
                    .on_input(Message::RuleDescChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
                ai_button,
            ]
            .spacing(6)
            .align_y(iced::Alignment::End),
        ]
        .spacing(4),
    ]
    .spacing(10);

    let ai_panel: Element<'a, Message> = if ai.loading {
        column![text("✦ Mejorando regla con IA…").size(12)]
            .spacing(4)
            .into()
    } else if let Some(s) = ai.suggestion {
        let title_text: Element<'a, Message> = if !s.title.is_empty() {
            text(format!("Título: {}", s.title))
                .size(14)
                .color(iced::Color::from_rgb(0.20, 0.45, 0.85))
                .into()
        } else {
            text("").size(14).into()
        };
        let desc_text: Element<'a, Message> = if !s.description.is_empty() {
            text(format!("Descripción: {}", s.description))
                .size(13)
                .color(iced::Color::from_rgb(0.45, 0.45, 0.5))
                .into()
        } else {
            text("").size(13).into()
        };
        column![
            text("Sugerencia de la IA").size(12),
            title_text,
            desc_text,
            row![
                iced::widget::Space::new().width(Length::Fill),
                button(text("Descartar").size(12))
                    .on_press(Message::AiClearSuggestion)
                    .padding([4, 10]),
                button(text("Usar sugerencia").size(12))
                    .on_press(Message::AiApplyRuleImprovement {
                        title: s.title.clone(),
                        description: s.description.clone(),
                    })
                    .padding([4, 10]),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(6)
        .into()
    } else if let Some(err) = ai.error {
        column![
            text(format!("✗ {err}")).size(12).color(ERROR_COLOR),
            row![
                iced::widget::Space::new().width(Length::Fill),
                button(text("Cerrar").size(12))
                    .on_press(Message::AiClearSuggestion)
                    .padding([3, 8]),
            ],
        ]
        .spacing(4)
        .into()
    } else {
        column![].into()
    };

    let error_widget: Element<'a, Message> = match error {
        Some(msg) => text(msg).size(13).color(ERROR_COLOR).into(),
        None => text("").size(13).into(),
    };

    let add_btn = button(text("+ Agregar regla").size(14))
        .on_press(Message::CreateRule(feature_id.clone(), project_id.clone()))
        .padding([8, 20]);

    let nav = row![
        button(text("← Funcionalidades").size(13))
            .on_press(Message::GoToFeatures(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Generar escenarios").size(13))
            .on_press(Message::GoToScenarioReview(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let ambiguity_btn = row![
        button(text("🔍 Revisar ambigüedad con IA").size(13))
            .on_press(Message::AiDetectAmbiguity(
                project_id.clone(),
                feature_id.clone()
            ))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        text("Analiza las reglas en busca de términos vagos")
            .size(11)
            .color(HINT_COLOR),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        rule_list,
        form,
        ai_panel,
        error_widget,
        add_btn,
        ambiguity_btn,
        nav
    ]
    .spacing(20)
    .padding(32)
    .max_width(720);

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
