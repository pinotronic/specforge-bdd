use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, row, text},
};

use specforge_bdd::domain::ids::ProjectId;

use crate::ui::{
    components::help_panel::help_panel,
    message::Message,
    theme::{CONTENT_BG, MUTED_COLOR},
};

pub fn deployment_screen<'a>(
    project_id: &'a ProjectId,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Implementación").size(22);

    let guide = help_panel(
        "Etapa de implementación",
        &[
            "Verifica que todos los artefactos del proyecto están listos para el release.",
            "• Exporta el paquete completo con toda la documentación",
            "• Confirma que todos los criterios de preparación están cumplidos",
            "• Documenta el proceso de despliegue y rollback",
        ],
    );

    let checklist_items: &[&str] = &[
        "Todos los escenarios BDD están exportados",
        "Plan TDD completo y exportado",
        "Riesgos mitigados o aceptados",
        "Validación aprobada",
        "Documentación actualizada",
        "Equipo asignado a tareas",
        "Revisión SOLID completada",
        "Patrones de diseño documentados",
    ];

    let checklist_widgets: Vec<Element<'a, Message>> = checklist_items
        .iter()
        .map(|item| text(format!("- [ ] {item}")).size(14).into())
        .collect();

    let checklist_col = column(checklist_widgets).spacing(6);

    let export_btn = button(text("Exportar paquete completo").size(14))
        .on_press(Message::ExportFullPackage)
        .padding([8, 20]);

    let export_widget: Element<'a, Message> = match export_result {
        Some(msg) => text(msg).size(13).color(MUTED_COLOR).into(),
        None => text("").size(13).into(),
    };

    let nav = row![
        button(text("← Auditoría").size(13))
            .on_press(Message::GoToAudit(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        checklist_col,
        export_btn,
        export_widget,
        nav
    ]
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
