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

pub fn design_patterns_screen<'a>(
    project_id: &'a ProjectId,
    pattern_preview: Option<&'a str>,
    solid_preview: Option<&'a str>,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Diseño y Patrones").size(22);

    let guide = help_panel(
        "Etapa de diseño",
        &[
            "Los patrones de diseño son soluciones reutilizables a problemas comunes de software.",
            "• Creacionales: Factory Method, Builder, Singleton",
            "• Estructurales: Adapter, Decorator, Facade, Proxy",
            "• Comportamiento: Strategy, Observer, State, Command, Chain of Responsibility",
            "• Arquitecturales: Repository, CQRS",
            "SOLID: 5 principios fundamentales para diseño orientado a objetos robusto.",
        ],
    );

    let analyze_btn = button(text("Analizar y sugerir patrones").size(14))
        .on_press(Message::AnalyzePatterns(project_id.clone()))
        .padding([8, 20]);

    let pattern_section: Element<'a, Message> = if let Some(preview) = pattern_preview {
        column![
            text("Sugerencias de patrones").size(16),
            scrollable(
                text(preview)
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(MUTED_COLOR)
            )
            .height(Length::Fixed(300.0)),
            button(text("Exportar PATRONES_DISEÑO.md").size(13))
                .on_press(Message::ExportDesignPatterns)
                .padding([6, 16]),
        ]
        .spacing(10)
        .into()
    } else {
        text("Presiona 'Analizar y sugerir patrones' para generar sugerencias.")
            .size(13)
            .color(MUTED_COLOR)
            .into()
    };

    let solid_section: Element<'a, Message> = if let Some(preview) = solid_preview {
        column![
            text("Revisión SOLID").size(16),
            scrollable(
                text(preview)
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(MUTED_COLOR)
            )
            .height(Length::Fixed(300.0)),
            button(text("Exportar REVISION_SOLID.md").size(13))
                .on_press(Message::ExportSolidReview)
                .padding([6, 16]),
        ]
        .spacing(10)
        .into()
    } else {
        column![
            text("Revisión SOLID").size(16),
            text("La revisión SOLID se generará junto con el análisis de patrones.")
                .size(13)
                .color(MUTED_COLOR),
        ]
        .spacing(8)
        .into()
    };

    let export_widget: Element<'a, Message> = match export_result {
        Some(msg) => text(msg).size(13).color(MUTED_COLOR).into(),
        None => text("").size(13).into(),
    };

    let nav = row![
        button(text("← Análisis").size(13))
            .on_press(Message::GoToAnalysis(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Escenarios").size(13))
            .on_press(Message::GoToScenarioReview(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        analyze_btn,
        pattern_section,
        solid_section,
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
