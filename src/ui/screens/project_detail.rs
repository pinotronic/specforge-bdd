use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, text, text_input},
};

use specforge_bdd::domain::project::Project;

use crate::ui::{
    components::{help_panel::help_panel, progress_card::progress_card},
    message::Message,
    theme::{CONTENT_BG, HINT_COLOR},
};

pub fn project_detail_screen<'a>(
    project: &'a Project,
    objective_draft: &'a str,
    next_action: String,
    progress_percent: u8,
) -> Element<'a, Message> {
    let heading = text("Información del proyecto").size(22);

    let guide = help_panel(
        "Paso 1 de 6 — Información general",
        &[
            "El objetivo describe el problema que el sistema debe resolver.",
            "Sé concreto: ej. 'Permitir a los técnicos agendar citas desde su celular'.",
            "Este texto aparecerá en el README y la especificación exportada.",
            "Cuando termines, avanza a 'Registrar actores' con el botón →.",
        ],
    );

    let name_row = row![
        text("Nombre:").size(14).width(140),
        text(project.name()).size(15),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(8);

    let level_row = row![
        text("Nivel:").size(14).width(140),
        text(project.specification_level().to_string()).size(14),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(8);

    let objective_field = column![
        text("Objetivo *").size(14),
        text_input(
            "Describe el objetivo principal del sistema",
            objective_draft
        )
        .on_input(Message::ProjectObjectiveChanged)
        .padding([8, 12])
        .size(15),
        button(text("Guardar objetivo").size(13))
            .on_press(Message::SaveProjectObjective(project.id().clone()))
            .padding([6, 16]),
    ]
    .spacing(6);

    let hint = text(next_action).size(13).color(HINT_COLOR);

    let card = progress_card(progress_percent, "");

    let ai_btn = button(text("✨ Sugerir estructura con IA").size(13))
        .on_press(Message::AiSuggestStructure(project.id().clone()))
        .padding([6, 14]);

    let nav_btn = button(text("→ Registrar actores").size(14))
        .on_press(Message::GoToActors(project.id().clone()))
        .padding([8, 20]);

    let content = column![
        heading,
        guide,
        name_row,
        level_row,
        objective_field,
        hint,
        card,
        ai_btn,
        nav_btn
    ]
    .spacing(20)
    .padding(32)
    .max_width(640);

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
