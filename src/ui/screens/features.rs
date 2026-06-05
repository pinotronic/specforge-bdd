use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, scrollable, text, text_input},
};

use specforge_bdd::domain::{feature::Feature, ids::ProjectId};

use crate::ui::{message::Message, theme::CONTENT_BG};

pub fn features_screen<'a>(
    project_id: &'a ProjectId,
    features: &'a [Feature],
    code: &'a str,
    title: &'a str,
    error: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Funcionalidades").size(22);

    let feat_list: Element<'a, Message> = if features.is_empty() {
        text("No hay funcionalidades registradas.")
            .size(14)
            .color(iced::Color::from_rgb(0.5, 0.5, 0.5))
            .into()
    } else {
        let rows: Vec<Element<'a, Message>> = features
            .iter()
            .map(|f| {
                row![
                    text(format!("{}: {}", f.code(), f.title()))
                        .size(14)
                        .width(Length::Fill),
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
            })
            .collect();
        scrollable(column(rows).spacing(6)).into()
    };

    let form = column![
        text("Nueva funcionalidad").size(16),
        row![
            column![
                text("Código *").size(13),
                text_input("Ej. FUN-001", code)
                    .on_input(Message::FeatureCodeChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(140),
            ]
            .spacing(4),
            column![
                text("Título *").size(13),
                text_input("Ej. Registro de técnicos", title)
                    .on_input(Message::FeatureTitleChanged)
                    .padding([7, 10])
                    .size(14)
                    .width(Length::Fill),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12),
    ]
    .spacing(10);

    let error_widget: Element<'a, Message> = match error {
        Some(msg) => text(msg)
            .size(13)
            .color(iced::Color::from_rgb(0.85, 0.2, 0.2))
            .into(),
        None => text("").size(13).into(),
    };

    let add_btn = button(text("+ Agregar funcionalidad").size(14))
        .on_press(Message::CreateFeature(project_id.clone()))
        .padding([8, 20]);

    let nav = row![
        button(text("← Actores").size(13))
            .on_press(Message::GoToActors(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Escenarios").size(13))
            .on_press(Message::GoToScenarioReview(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![heading, feat_list, form, error_widget, add_btn, nav]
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
