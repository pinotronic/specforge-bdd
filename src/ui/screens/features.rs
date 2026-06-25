use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, scrollable, text, text_editor, text_input},
};

use specforge_bdd::domain::{feature::Feature, ids::ProjectId};

use crate::ui::{
    components::{empty_state::empty_state, help_panel::help_panel},
    message::Message,
    theme::{CONTENT_BG, ERROR_COLOR},
};

pub struct FeatureEditDraft<'a> {
    pub editing: Option<&'a specforge_bdd::domain::ids::FeatureId>,
    pub code: &'a str,
    pub title: &'a str,
    pub description_content: &'a text_editor::Content,
    pub error: Option<&'a str>,
}

pub struct FeatureAiState<'a> {
    pub loading: bool,
    pub configured: bool,
    pub suggestion: Option<&'a str>,
    pub suggestion_label: Option<&'a str>,
    pub error: Option<&'a str>,
    pub for_description: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn features_screen<'a>(
    project_id: &'a ProjectId,
    features: &'a [Feature],
    code: &'a str,
    title: &'a str,
    description_content: &'a text_editor::Content,
    error: Option<&'a str>,
    edit: FeatureEditDraft<'a>,
    ai: FeatureAiState<'a>,
) -> Element<'a, Message> {
    let heading = text("Funcionalidades").size(22);

    let guide = help_panel(
        "Paso 3 de 6 — ¿Qué es una funcionalidad?",
        &[
            "Una funcionalidad describe qué puede hacer el sistema.",
            "Código: identificador único, ej. FUN-001, FUN-002 (puedes editarlo después).",
            "Título: descripción breve, ej. 'Registro de técnicos' o 'Consulta de agenda'.",
            "Reordena con ↑/↓ y edita con el botón 'Editar' para retocar código, título o descripción.",
            "Desde la lista, usa el botón 'Reglas' para definir las restricciones de cada funcionalidad.",
        ],
    );

    let feat_list: Element<'a, Message> = if features.is_empty() {
        empty_state(
            "No hay funcionalidades registradas.",
            "Agrega la primera funcionalidad con el formulario.",
        )
    } else {
        let rows: Vec<Element<'a, Message>> = features
            .iter()
            .enumerate()
            .map(|(index, f)| {
                render_feature_row(
                    project_id,
                    f,
                    index,
                    features.len(),
                    edit.editing,
                    edit.code,
                    edit.title,
                    edit.description_content,
                    edit.error,
                )
            })
            .collect();
        scrollable(column(rows).spacing(6))
            .height(Length::Fill)
            .into()
    };

    let ai_disabled = ai.loading || !ai.configured;
    let title_ai_label = if ai.loading && !ai.for_description {
        "✨ Mejorando…"
    } else {
        "✨ Mejorar"
    };
    let title_ai_button = button(text(title_ai_label).size(13))
        .on_press_maybe(if ai_disabled {
            None
        } else {
            Some(Message::AiSuggestFeatureTitle(project_id.clone()))
        })
        .padding([7, 12]);

    let desc_ai_label = if ai.loading && ai.for_description {
        "✨ Mejorando…"
    } else {
        "✨ Mejorar"
    };
    let desc_ai_button = button(text(desc_ai_label).size(13))
        .on_press_maybe(if ai_disabled {
            None
        } else {
            Some(Message::AiSuggestFeatureDescription(project_id.clone()))
        })
        .padding([7, 12]);

    let form_section = column![
        text("Nueva funcionalidad").size(16),
        column![
            text("Código *").size(13),
            text_input("Ej. FUN-001", code)
                .on_input(Message::FeatureCodeChanged)
                .padding([7, 10])
                .size(14)
                .width(Length::Fill),
        ]
        .spacing(4),
        column![
            row![
                text("Título *").size(13),
                iced::widget::Space::new().width(Length::Fill),
            ],
            row![
                text_input("Ej. Registro de técnicos", title)
                    .on_input(Message::FeatureTitleChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
                title_ai_button,
            ]
            .spacing(6)
            .align_y(iced::Alignment::End),
        ]
        .spacing(4),
        column![
            text("Descripción").size(13),
            row![
                text_editor(description_content)
                    .on_action(Message::FeatureDescriptionAction)
                    .placeholder("Explica qué debe hacer esta funcionalidad…")
                    .padding([7, 10])
                    .size(14)
                    .height(80),
                desc_ai_button,
            ]
            .spacing(6)
            .align_y(iced::Alignment::Start),
        ]
        .spacing(4),
    ]
    .spacing(10)
    .width(Length::Fill);

    let ai_panel: Element<'a, Message> = if ai.loading {
        let msg = if ai.for_description {
            "✦ Mejorando descripción con IA…"
        } else {
            "✦ Mejorando título con IA…"
        };
        column![text(msg).size(12),].spacing(4).into()
    } else if let Some(suggestion) = ai.suggestion {
        let label = ai.suggestion_label.unwrap_or("Sugerencia de IA");
        let apply_msg = if ai.for_description {
            Message::AiApplyFeatureDescriptionSuggestion(suggestion.to_owned())
        } else {
            Message::AiApplyFeatureTitleSuggestion(suggestion.to_owned())
        };
        column![
            text(label).size(12),
            text(suggestion)
                .size(14)
                .width(Length::Fill)
                .color(iced::Color::from_rgb(0.20, 0.45, 0.85)),
            row![
                iced::widget::Space::new().width(Length::Fill),
                button(text("Descartar").size(12))
                    .on_press(Message::AiClearSuggestion)
                    .padding([4, 10]),
                button(text("Usar sugerencia").size(12))
                    .on_press(apply_msg)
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

    let form_error_widget: Element<'a, Message> = match error {
        Some(msg) => text(msg).size(13).color(ERROR_COLOR).into(),
        None => text("").size(13).into(),
    };

    let add_btn = button(text("+ Agregar funcionalidad").size(14))
        .on_press(Message::CreateFeature(project_id.clone()))
        .padding([8, 20])
        .width(Length::Fill);

    let sidebar = column![
        form_section,
        form_error_widget,
        ai_panel,
        add_btn,
        iced::widget::Space::new().height(Length::Fill),
        row![
            button(text("← Actores").size(13))
                .on_press(Message::GoToActors(project_id.clone()))
                .padding([6, 14]),
            button(text("→ Escenarios").size(13))
                .on_press(Message::GoToScenarioReview(project_id.clone()))
                .padding([6, 14]),
        ]
        .spacing(8),
    ]
    .spacing(20)
    .width(Length::Fixed(290.0))
    .height(Length::Fill);

    let list_pane = column![feat_list]
        .spacing(0)
        .width(Length::Fill)
        .height(Length::Fill);

    let body = row![list_pane, sidebar].spacing(24).height(Length::Fill);

    let content = column![heading, guide, body]
        .spacing(20)
        .padding(32)
        .width(Length::Fill)
        .height(Length::Fill);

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

#[allow(clippy::too_many_arguments)]
fn render_feature_row<'a>(
    project_id: &'a ProjectId,
    f: &'a Feature,
    index: usize,
    total: usize,
    editing_feature: Option<&'a specforge_bdd::domain::ids::FeatureId>,
    edit_code: &'a str,
    edit_title: &'a str,
    edit_description_content: &'a text_editor::Content,
    edit_error: Option<&'a str>,
) -> Element<'a, Message> {
    let is_editing = editing_feature == Some(f.id());

    if is_editing {
        column![
            row![
                column![
                    text("Código").size(11),
                    text_input("FUN-001", edit_code)
                        .on_input(Message::EditFeatureCodeChanged)
                        .padding([5, 8])
                        .size(13)
                        .width(140),
                ]
                .spacing(2),
                column![
                    text("Título").size(11),
                    text_input("Título de la funcionalidad", edit_title)
                        .on_input(Message::EditFeatureTitleChanged)
                        .padding([5, 8])
                        .size(13)
                        .width(Length::Fill),
                ]
                .spacing(2)
                .width(Length::Fill),
            ]
            .spacing(10),
            column![
                text("Descripción (opcional)").size(11),
                text_editor(edit_description_content)
                    .on_action(Message::EditFeatureDescriptionAction)
                    .placeholder("Descripción")
                    .padding([5, 8])
                    .size(13)
                    .height(60),
            ]
            .spacing(2),
            match edit_error {
                Some(msg) => text(msg).size(12).color(ERROR_COLOR),
                None => text("").size(12),
            },
            row![
                iced::widget::Space::new().width(Length::Fill),
                button(text("Cancelar").size(12))
                    .on_press(Message::CancelFeatureEdit)
                    .padding([4, 12]),
                button(text("Guardar").size(12))
                    .on_press(Message::SaveFeatureEdit(project_id.clone()))
                    .padding([4, 12]),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(6)
        .into()
    } else {
        let up_disabled = index == 0;
        let down_disabled = index + 1 >= total;
        row![
            column![
                button(text("↑").size(13))
                    .on_press_maybe(if up_disabled {
                        None
                    } else {
                        Some(Message::MoveFeatureUp(f.id().clone(), project_id.clone()))
                    })
                    .padding([2, 8])
                    .width(32),
                button(text("↓").size(13))
                    .on_press_maybe(if down_disabled {
                        None
                    } else {
                        Some(Message::MoveFeatureDown(f.id().clone(), project_id.clone()))
                    })
                    .padding([2, 8])
                    .width(32),
            ]
            .spacing(2),
            text(format!("{}: {}", f.code(), f.title()))
                .size(14)
                .width(Length::Fill),
            button(text("Editar").size(12))
                .on_press(Message::StartEditFeature(
                    f.id().clone(),
                    project_id.clone()
                ))
                .padding([3, 10]),
            button(text("Reglas").size(12))
                .on_press(Message::GoToRules(project_id.clone(), f.id().clone()))
                .padding([3, 10]),
            button(text("✕").size(12))
                .on_press(Message::DeleteFeature(f.id().clone(), project_id.clone()))
                .padding([3, 8]),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    }
}
