use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, pick_list, row, scrollable, text, text_input},
};

use specforge_bdd::domain::{actor::Actor, enums::ActorKind, ids::ProjectId};

use crate::ui::{
    components::{empty_state::empty_state, help_panel::help_panel},
    message::Message,
    theme::{CONTENT_BG, ERROR_COLOR},
};

pub fn actors_screen<'a>(
    project_id: &'a ProjectId,
    actors: &'a [Actor],
    name: &'a str,
    kind: &ActorKind,
    description: &'a str,
    error: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Actores del sistema").size(22);

    let guide = help_panel(
        "Paso 2 de 6 — ¿Qué es un actor?",
        &[
            "Un actor es quien interactúa con el sistema. Puede ser:",
            "• Persona — usuario humano (ej. Recepcionista, Gerente, Técnico)",
            "• Sistema externo — API o servicio de terceros (ej. Pasarela de pagos)",
            "• Proceso automático — tarea programada (ej. Envío de reportes nocturnos)",
            "Agrega todos los actores que tengan algún rol en el sistema.",
        ],
    );

    let actor_list: Element<'a, Message> = if actors.is_empty() {
        empty_state(
            "No hay actores registrados.",
            "Agrega el primero con el formulario.",
        )
    } else {
        let rows: Vec<Element<'a, Message>> = actors
            .iter()
            .map(|a| {
                let label = format!("{} — {}", a.name(), a.kind());
                row![
                    text(label).size(14).width(Length::Fill),
                    button(text("✕").size(12))
                        .on_press(Message::DeleteActor(a.id().clone(), project_id.clone()))
                        .padding([3, 8]),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
                .into()
            })
            .collect();
        scrollable(column(rows).spacing(6)).into()
    };

    let kinds: Vec<ActorKind> = vec![
        ActorKind::Person,
        ActorKind::ExternalSystem,
        ActorKind::AutomatedProcess,
    ];

    let form = column![
        text("Nuevo actor").size(16),
        row![
            column![
                text("Nombre *").size(13),
                text_input("Ej. Recepcionista", name)
                    .on_input(Message::ActorNameChanged)
                    .padding([7, 10])
                    .size(14),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text("Tipo").size(13),
                pick_list(kinds, Some(kind.clone()), Message::ActorKindChanged).padding([7, 10]),
            ]
            .spacing(4),
        ]
        .spacing(12),
        column![
            text("Descripción (opcional)").size(13),
            text_input("Responsabilidades del actor…", description)
                .on_input(Message::ActorDescChanged)
                .padding([7, 10])
                .size(14),
        ]
        .spacing(4),
    ]
    .spacing(10);

    let error_widget: Element<'a, Message> = match error {
        Some(msg) => text(msg).size(13).color(ERROR_COLOR).into(),
        None => text("").size(13).into(),
    };

    let add_btn = button(text("+ Agregar actor").size(14))
        .on_press(Message::CreateActor(project_id.clone()))
        .padding([8, 20]);

    let nav = row![
        button(text("← Información").size(13))
            .on_press(Message::GoToProjectInfo(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Funcionalidades").size(13))
            .on_press(Message::GoToFeatures(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![heading, guide, actor_list, form, error_widget, add_btn, nav]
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
