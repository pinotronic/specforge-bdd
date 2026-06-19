use iced::{
    Background, Border, Element, Font, Length,
    widget::{button, column, container, row, scrollable, text},
};

use specforge_bdd::domain::ids::ProjectId;

use crate::ui::{
    components::help_panel::help_panel,
    message::Message,
    theme::{CONTENT_BG, MUTED_COLOR},
};

pub fn audit_screen<'a>(
    project_id: &'a ProjectId,
    solid_preview: Option<&'a str>,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Auditoría SOLID").size(22);

    let guide = help_panel(
        "Principios SOLID",
        &[
            "S — Single Responsibility: Una clase, una razón para cambiar",
            "O — Open/Closed: Abierto para extensión, cerrado para modificación",
            "L — Liskov Substitution: Las subclases deben poder sustituir a sus superclases",
            "I — Interface Segregation: Interfaces específicas son mejores que una general",
            "D — Dependency Inversion: Depende de abstracciones, no de implementaciones",
        ],
    );

    let generate_btn = button(text("Generar revisión SOLID").size(14))
        .on_press(Message::GenerateSolidReview(project_id.clone()))
        .padding([8, 20]);

    let solid_checklist: Element<'a, Message> = {
        let principles: &[(&str, &str)] = &[
            ("S", "¿Cada módulo tiene una única responsabilidad?"),
            ("O", "¿Se puede extender sin modificar el código existente?"),
            ("L", "¿Las subclases respetan el contrato de la clase base?"),
            ("I", "¿Las interfaces son específicas y no sobrecargadas?"),
            ("D", "¿La lógica de negocio depende de abstracciones?"),
        ];
        let items: Vec<Element<'a, Message>> = principles
            .iter()
            .map(|(letter, question)| text(format!("[{letter}] - [ ] {question}")).size(13).into())
            .collect();
        column(items).spacing(6).into()
    };

    let preview_section: Element<'a, Message> = if let Some(preview) = solid_preview {
        column![
            text("Reporte SOLID generado").size(16),
            scrollable(
                text(preview)
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(MUTED_COLOR)
            )
            .height(Length::Fixed(350.0)),
            button(text("Exportar REVISION_SOLID.md").size(13))
                .on_press(Message::ExportSolidReview)
                .padding([6, 16]),
        ]
        .spacing(10)
        .into()
    } else {
        text("Presiona 'Generar revisión SOLID' para crear el reporte.")
            .size(13)
            .color(MUTED_COLOR)
            .into()
    };

    let export_widget: Element<'a, Message> = match export_result {
        Some(msg) => text(msg).size(13).color(MUTED_COLOR).into(),
        None => text("").size(13).into(),
    };

    let nav = row![
        button(text("← Validación").size(13))
            .on_press(Message::GoToValidation(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Implementación").size(13))
            .on_press(Message::GoToDeployment(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        generate_btn,
        solid_checklist,
        preview_section,
        export_widget,
        nav,
    ]
    .spacing(20)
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
