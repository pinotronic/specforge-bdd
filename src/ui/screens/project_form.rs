use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, pick_list, row, text, text_input},
};

use specforge_bdd::domain::enums::SpecificationLevel;

use crate::ui::{components::help_panel::help_panel, message::Message, theme::CONTENT_BG};

pub fn project_form_screen<'a>(
    name: &'a str,
    level: &SpecificationLevel,
    error: Option<&'a str>,
) -> Element<'a, Message> {
    let title = text("Nuevo proyecto").size(22);

    let guide = help_panel(
        "Nivel de especificación",
        &[
            "Básico  — Genera requisitos y escenarios BDD en formato Gherkin.",
            "Intermedio — Agrega un Plan TDD con casos de prueba sugeridos.",
            "Formal  — Incluye especificación Z con estados, invariantes y operaciones.",
            "Puedes cambiar el nivel en cualquier momento sin perder datos.",
        ],
    );

    let name_field = column![
        text("Nombre del proyecto *").size(14),
        text_input("Ej. Agenda médica", name)
            .on_input(Message::FormNameChanged)
            .padding([8, 12])
            .size(15),
    ]
    .spacing(6);

    let level_options: Vec<SpecificationLevel> = vec![
        SpecificationLevel::Basic,
        SpecificationLevel::Intermediate,
        SpecificationLevel::Formal,
    ];

    let level_field = column![
        text("Nivel de especificación").size(14),
        pick_list(
            level_options,
            Some(level.clone()),
            Message::FormLevelChanged
        )
        .padding([8, 12]),
    ]
    .spacing(6);

    let error_widget: Element<'a, Message> = if let Some(msg) = error {
        text(msg)
            .size(13)
            .color(iced::Color::from_rgb(0.85, 0.2, 0.2))
            .into()
    } else {
        text("").size(13).into()
    };

    let buttons = row![
        button(text("Cancelar").size(14))
            .on_press(Message::GoToHome)
            .padding([8, 20]),
        iced::widget::Space::new().width(iced::Length::Fill),
        button(text("Crear proyecto").size(14))
            .on_press(Message::CreateProject)
            .padding([8, 20]),
    ]
    .spacing(12)
    .align_y(iced::Alignment::Center);

    let form = column![title, guide, name_field, level_field, error_widget, buttons]
        .spacing(20)
        .max_width(560)
        .padding(32);

    container(form)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| iced::widget::container::Style {
            background: Some(Background::Color(CONTENT_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}
