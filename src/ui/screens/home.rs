use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, scrollable, text},
};

use specforge_bdd::domain::project::ProjectSummary;

use crate::ui::{
    components::{empty_state::empty_state, help_panel::help_panel},
    message::Message,
    theme::CONTENT_BG,
};

pub fn home_screen<'a>(
    projects: &'a [ProjectSummary],
    deleting: Option<&specforge_bdd::domain::ids::ProjectId>,
) -> Element<'a, Message> {
    let guide = help_panel(
        "¿Cómo empezar?",
        &[
            "1. Crea un nuevo proyecto con el botón '+ Nuevo proyecto'.",
            "2. Elige el nivel: Básico (BDD), Intermedio (BDD + TDD) o Formal (BDD + TDD + Z).",
            "3. Sigue el flujo guiado: Información → Actores → Funcionalidades → Reglas → Escenarios.",
            "Los proyectos se guardan automáticamente en tu equipo.",
        ],
    );

    let header = row![
        text("Proyectos recientes").size(22),
        iced::widget::Space::new().width(iced::Length::Fill),
        button(text("+ Nuevo proyecto").size(14))
            .on_press(Message::GoToNewProject)
            .padding([8u16, 16u16]),
    ]
    .align_y(iced::Alignment::Center);

    let project_list: Element<'a, Message> = if projects.is_empty() {
        container(empty_state(
            "No hay proyectos todavía.",
            "Crea el primero con el botón superior.",
        ))
        .padding([24, 0])
        .into()
    } else {
        let rows: Vec<Element<'a, Message>> =
            projects.iter().map(|p| project_row(p, deleting)).collect();
        scrollable(column(rows).spacing(8))
            .height(Length::Fill)
            .into()
    };

    let content = column![guide, header, project_list]
        .padding(24)
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| iced::widget::container::Style {
            background: Some(Background::Color(CONTENT_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}

fn project_row<'a>(
    p: &'a ProjectSummary,
    deleting: Option<&specforge_bdd::domain::ids::ProjectId>,
) -> Element<'a, Message> {
    let is_deleting = deleting == Some(&p.id);

    let name_col = column![
        text(&p.name).size(16),
        text(format!(
            "{} — v{}  ·  {}",
            p.specification_level,
            p.version,
            p.updated_at.format("%Y-%m-%d")
        ))
        .size(12)
        .color(iced::Color::from_rgb(0.5, 0.5, 0.5)),
    ]
    .spacing(2)
    .width(Length::Fill);

    let actions: Element<'a, Message> = if is_deleting {
        row![
            text("¿Eliminar?")
                .size(13)
                .color(iced::Color::from_rgb(0.8, 0.2, 0.2)),
            button(text("Sí").size(13))
                .on_press(Message::ConfirmDeleteProject(p.id.clone()))
                .padding([4, 10]),
            button(text("No").size(13))
                .on_press(Message::CancelDelete)
                .padding([4, 10]),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center)
        .into()
    } else {
        row![
            button(text("Abrir").size(13))
                .on_press(Message::OpenProject(p.id.clone()))
                .padding([4, 10]),
            button(text("Eliminar").size(13))
                .on_press(Message::RequestDeleteProject(p.id.clone()))
                .padding([4, 10]),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center)
        .into()
    };

    let card = row![name_col, actions]
        .align_y(iced::Alignment::Center)
        .padding([12, 16])
        .spacing(12);

    container(card)
        .width(Length::Fill)
        .style(|_theme| iced::widget::container::Style {
            background: Some(Background::Color(iced::Color::WHITE)),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: iced::Color::from_rgb(0.88, 0.88, 0.92),
            },
            ..Default::default()
        })
        .into()
}
