use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, scrollable, text},
};

use specforge_bdd::domain::ids::ProjectId;

use crate::ui::{
    components::help_panel::help_panel,
    message::Message,
    theme::{CONTENT_BG, HINT_COLOR},
};

pub fn scenario_review_screen<'a>(
    project_id: &'a ProjectId,
    preview: Option<&'a str>,
    export_result: Option<&'a str>,
    next_action: String,
) -> Element<'a, Message> {
    let heading = text("Revisión y generación de escenarios").size(22);

    let guide = help_panel(
        "Paso 5 de 6 — Escenarios Gherkin",
        &[
            "Los escenarios describen el comportamiento en formato Dado/Cuando/Entonces.",
            "1. Presiona 'Generar vista previa' para ver el Gherkin generado desde tus reglas.",
            "2. Revisa que cada escenario sea claro y tenga un resultado observable.",
            "3. Presiona 'Exportar' para guardar el archivo .feature en disco.",
            "✨ 'Sugerir escenarios con IA' propone casos adicionales (requiere proveedor configurado).",
        ],
    );

    let hint = text(next_action)
        .size(13)
        .color(iced::Color::from_rgb(0.3, 0.55, 0.85));

    let generate_btn = button(text("Generar vista previa .feature").size(14))
        .on_press(Message::GenerateFeatureFile(project_id.clone()))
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
        .height(Length::Fixed(300.0))
        .into(),
        None => text("Presiona el botón para generar la vista previa.")
            .size(13)
            .color(iced::Color::from_rgb(0.55, 0.55, 0.55))
            .into(),
    };

    let export_btn = {
        let b = button(text("Exportar archivo .feature").size(14)).padding([8, 20]);
        if preview.is_some() {
            b.on_press(Message::ExportFeatureFile)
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
        button(text("← Funcionalidades").size(13))
            .on_press(Message::GoToFeatures(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Plan TDD").size(13))
            .on_press(Message::GoToTddPlan(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let ai_row = row![
        button(text("✨ Sugerir escenarios con IA").size(13))
            .on_press(Message::AiSuggestScenarios(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(10),
        button(text("✨ Revisar coherencia").size(13))
            .on_press(Message::AiReviewCoherence(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        text("(requiere proveedor IA configurado)")
            .size(11)
            .color(HINT_COLOR),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        hint,
        generate_btn,
        preview_widget,
        export_btn,
        result_widget,
        ai_row,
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
