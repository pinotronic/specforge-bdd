use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, pick_list, row, scrollable, text, text_input},
};

use specforge_bdd::domain::{enums::TeamRole, ids::ProjectId, team_member::TeamMember};

use crate::ui::{
    components::{empty_state::empty_state, help_panel::help_panel},
    message::Message,
    theme::{CONTENT_BG, ERROR_COLOR},
};

pub fn team_screen<'a>(
    project_id: &'a ProjectId,
    members: &'a [TeamMember],
    name: &'a str,
    role: &TeamRole,
    email: &'a str,
    error: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Equipo del proyecto").size(22);

    let guide = help_panel(
        "Gestión del equipo",
        &[
            "Define los integrantes del equipo. El generador de tareas usará los roles para asignar responsabilidades.",
            "• El nombre es obligatorio",
            "• El email es opcional",
            "• Roles disponibles: Product Owner, Analista, Arquitecto, Desarrolladores, Tester, DevOps, Auditor, Tech Lead",
        ],
    );

    let member_list: Element<'a, Message> = if members.is_empty() {
        empty_state(
            "No hay miembros registrados.",
            "Agrega el primero con el formulario.",
        )
    } else {
        let rows: Vec<Element<'a, Message>> = members
            .iter()
            .map(|m| {
                let label = format!("{} — {}", m.name(), m.role());
                row![
                    text(label).size(14).width(Length::Fill),
                    button(text("✕").size(12))
                        .on_press(Message::DeleteTeamMember(
                            m.id().clone(),
                            project_id.clone()
                        ))
                        .padding([3, 8]),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
                .into()
            })
            .collect();
        scrollable(column(rows).spacing(6)).into()
    };

    let roles: Vec<TeamRole> = vec![
        TeamRole::ProductOwner,
        TeamRole::BusinessAnalyst,
        TeamRole::Architect,
        TeamRole::BackendDeveloper,
        TeamRole::FrontendDeveloper,
        TeamRole::FullStackDeveloper,
        TeamRole::Tester,
        TeamRole::DevOps,
        TeamRole::SecurityAuditor,
        TeamRole::TechLead,
    ];

    let form = column![
        text("Nuevo miembro").size(16),
        row![
            column![
                text("Nombre *").size(13),
                text_input("Ej. Ana García", name)
                    .on_input(Message::TeamMemberNameChanged)
                    .padding([7, 10])
                    .size(14),
            ]
            .spacing(4)
            .width(Length::Fill),
            column![
                text("Rol").size(13),
                pick_list(roles, Some(role.clone()), Message::TeamMemberRoleChanged)
                    .padding([7, 10]),
            ]
            .spacing(4),
        ]
        .spacing(12),
        column![
            text("Email (opcional)").size(13),
            text_input("ana@empresa.com", email)
                .on_input(Message::TeamMemberEmailChanged)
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

    let add_btn = button(text("+ Agregar miembro").size(14))
        .on_press(Message::CreateTeamMember(project_id.clone()))
        .padding([8, 20]);

    let nav = row![
        button(text("← Funcionalidades").size(13))
            .on_press(Message::GoToFeatures(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Tareas").size(13))
            .on_press(Message::GoToTasks(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading,
        guide,
        member_list,
        form,
        error_widget,
        add_btn,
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
