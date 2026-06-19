use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, scrollable, text},
};

use specforge_bdd::domain::ids::ProjectId;

use crate::ui::{components::help_panel::help_panel, message::Message, theme::CONTENT_BG};

pub fn tdd_plan_screen<'a>(
    project_id: &'a ProjectId,
    preview: Option<&'a str>,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Plan TDD").size(22);

    let guide = help_panel(
        "Paso 6 de 6 — ¿Qué es el Plan TDD?",
        &[
            "El plan TDD lista los casos de prueba que debes implementar antes de escribir código.",
            "Por cada regla de negocio se generan dos casos:",
            "• Caso aceptado — verifica que la regla se cumple en condiciones normales.",
            "• Caso rechazado — verifica que el sistema rechaza datos que violan la regla.",
            "Exporta PLAN_TDD.md y úsalo como guía durante el desarrollo.",
        ],
    );

    let description = text(
        "Casos de prueba sugeridos derivados de las reglas de negocio. \
         Dos por regla: caso aceptado y caso rechazado.",
    )
    .size(13)
    .color(iced::Color::from_rgb(0.4, 0.4, 0.45));

    let generate_btn = button(text("Generar plan TDD").size(14))
        .on_press(Message::GenerateTddPlan(project_id.clone()))
        .padding([8, 20]);

    let preview_widget: Element<'a, Message> = match preview {
        Some(content) => scrollable(
            container(text(content).size(12).font(iced::Font::MONOSPACE))
                .padding(12)
                .style(|_| iced::widget::container::Style {
                    background: Some(Background::Color(iced::Color::from_rgb(0.95, 0.95, 0.92))),
                    border: Border {
                        radius: 6.0.into(),
                        width: 1.0,
                        color: iced::Color::from_rgb(0.8, 0.8, 0.75),
                    },
                    ..Default::default()
                }),
        )
        .height(Length::Fixed(340.0))
        .into(),
        None => text("Presiona el botón para generar el plan TDD.")
            .size(13)
            .color(iced::Color::from_rgb(0.55, 0.55, 0.55))
            .into(),
    };

    let export_btn = {
        let b = button(text("Exportar PLAN_TDD.md").size(14)).padding([8, 20]);
        if preview.is_some() {
            b.on_press(Message::ExportTddPlan)
        } else {
            b
        }
    };

    let result_widget: Element<'a, Message> = match export_result {
        Some(msg) => {
            let color = if msg.starts_with("Error") {
                iced::Color::from_rgb(0.85, 0.2, 0.2)
            } else {
                iced::Color::from_rgb(0.2, 0.6, 0.3)
            };
            text(msg).size(13).color(color).into()
        }
        None => text("").size(13).into(),
    };

    let nav = row![
        button(text("← Escenarios").size(13))
            .on_press(Message::GoToScenarioReview(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Especificación Formal Z").size(13))
            .on_press(Message::GoToFormalSpec(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        description,
        generate_btn,
        preview_widget,
        export_btn,
        result_widget,
        nav
    ]
    .spacing(20)
    .padding(32)
    .max_width(800);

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
