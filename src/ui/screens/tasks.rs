use iced::{
    Background, Border, Color, Element, Length,
    widget::{button, column, container, pick_list, row, scrollable, text},
};

use specforge_bdd::domain::{
    enums::{SdlcStage, TaskPriority, TaskStatus},
    ids::ProjectId,
    task::Task,
    team_member::TeamMember,
};

use crate::ui::{
    components::help_panel::help_panel,
    message::{Message, StageFilter, StatusFilter},
    theme::{
        ACCENT, CONTENT_BG, ERROR_COLOR, HINT_COLOR, MUTED_COLOR, SUCCESS_COLOR, WARNING_COLOR,
    },
};

pub fn tasks_screen<'a>(
    project_id: &'a ProjectId,
    tasks: &'a [Task],
    team_members: &'a [TeamMember],
    stage_filter: &'a StageFilter,
    status_filter: &'a StatusFilter,
    export_result: Option<&'a str>,
) -> Element<'a, Message> {
    let heading = text("Backlog de tareas").size(22);

    let guide = help_panel(
        "Backlog interactivo",
        &[
            "• 'Sembrar backlog inicial' genera tareas por rol y etapa SDLC basadas en tu proyecto",
            "• Haz clic en el estado de una tarea para avanzarla: Pendiente → En progreso → Hecho → Bloqueado",
            "• Filtra por etapa o estado para enfocarte en lo que importa ahora",
            "• Exporta a JSON para importar en Jira, Linear o GitHub Projects",
        ],
    );

    // Stats row
    let total = tasks.len();
    let pending = tasks
        .iter()
        .filter(|t| t.status() == &TaskStatus::Pending)
        .count();
    let in_progress = tasks
        .iter()
        .filter(|t| t.status() == &TaskStatus::InProgress)
        .count();
    let done = tasks
        .iter()
        .filter(|t| t.status() == &TaskStatus::Done)
        .count();
    let blocked = tasks
        .iter()
        .filter(|t| t.status() == &TaskStatus::Blocked)
        .count();

    let stats = row![
        text(format!("Total: {total}")).size(13),
        text("  ·  ").size(13).color(MUTED_COLOR),
        text(format!("Pendientes: {pending}"))
            .size(13)
            .color(MUTED_COLOR),
        text("  ·  ").size(13).color(MUTED_COLOR),
        text(format!("En progreso: {in_progress}"))
            .size(13)
            .color(ACCENT),
        text("  ·  ").size(13).color(MUTED_COLOR),
        text(format!("Hechas: {done}"))
            .size(13)
            .color(SUCCESS_COLOR),
        text("  ·  ").size(13).color(MUTED_COLOR),
        text(format!("Bloqueadas: {blocked}"))
            .size(13)
            .color(ERROR_COLOR),
    ]
    .spacing(0);

    // Filter options
    let stage_opts: Vec<StageFilter> = {
        let mut v = vec![StageFilter::All];
        v.extend(
            [
                SdlcStage::Requirements,
                SdlcStage::Analysis,
                SdlcStage::Design,
                SdlcStage::Specification,
                SdlcStage::TestCreation,
                SdlcStage::Coding,
                SdlcStage::Validation,
                SdlcStage::Audit,
                SdlcStage::Implementation,
            ]
            .into_iter()
            .map(StageFilter::Stage),
        );
        v
    };

    let status_opts: Vec<StatusFilter> = vec![
        StatusFilter::All,
        StatusFilter::Status(TaskStatus::Pending),
        StatusFilter::Status(TaskStatus::InProgress),
        StatusFilter::Status(TaskStatus::Done),
        StatusFilter::Status(TaskStatus::Blocked),
    ];

    let filters = row![
        text("Etapa:").size(13),
        pick_list(
            stage_opts,
            Some(stage_filter.clone()),
            Message::BacklogStageFilterChanged,
        )
        .padding([6, 10])
        .width(200),
        iced::widget::Space::new().width(16),
        text("Estado:").size(13),
        pick_list(
            status_opts,
            Some(status_filter.clone()),
            Message::BacklogStatusFilterChanged,
        )
        .padding([6, 10])
        .width(180),
    ]
    .align_y(iced::Alignment::Center)
    .spacing(8);

    // Seed button (disabled when tasks already exist)
    let seed_builder = button(text("Sembrar backlog inicial").size(13)).padding([7, 16]);
    let seed_btn: Element<'a, Message> = if tasks.is_empty() {
        seed_builder
            .on_press(Message::SeedBacklog(project_id.clone()))
            .into()
    } else {
        seed_builder.into()
    };

    let export_btn = button(text("Exportar JSON").size(13))
        .on_press(Message::ExportBacklogJson)
        .padding([7, 16]);

    let btn_row: Element<'a, Message> = row![seed_btn, export_btn].spacing(12).into();

    let export_msg: Element<'a, Message> = match export_result {
        Some(msg) => text(msg).size(12).color(MUTED_COLOR).into(),
        None => text("").size(12).into(),
    };

    // Filter tasks
    let visible: Vec<&'a Task> = tasks
        .iter()
        .filter(|t| {
            let stage_ok = match stage_filter {
                StageFilter::All => true,
                StageFilter::Stage(s) => t.stage() == s,
            };
            let status_ok = match status_filter {
                StatusFilter::All => true,
                StatusFilter::Status(s) => t.status() == s,
            };
            stage_ok && status_ok
        })
        .collect();

    // Build grouped list
    let mut list_col: iced::widget::Column<'a, Message> = column![].spacing(6);

    if tasks.is_empty() {
        list_col = list_col.push(
            text("No hay tareas. Presiona 'Sembrar backlog inicial' para generar tareas a partir del contenido del proyecto.")
                .size(13)
                .color(MUTED_COLOR),
        );
    } else if visible.is_empty() {
        list_col = list_col.push(
            text("Ninguna tarea coincide con los filtros seleccionados.")
                .size(13)
                .color(MUTED_COLOR),
        );
    } else {
        for member in team_members {
            let member_tasks: Vec<&'a Task> = visible
                .iter()
                .copied()
                .filter(|t| t.assignee_id().map(|id| id == member.id()).unwrap_or(false))
                .collect();
            if member_tasks.is_empty() {
                continue;
            }
            list_col = list_col.push(section_header(member.name(), &member.role().to_string()));
            for t in member_tasks {
                list_col = list_col.push(task_row(t));
            }
        }

        let unassigned: Vec<&'a Task> = visible
            .iter()
            .copied()
            .filter(|t| t.assignee_id().is_none())
            .collect();
        if !unassigned.is_empty() {
            list_col = list_col.push(section_header("Sin asignar", ""));
            for t in unassigned {
                list_col = list_col.push(task_row(t));
            }
        }
    }

    let task_list = scrollable(list_col.padding([0, 4])).height(Length::Fixed(400.0));

    let nav = row![
        button(text("← Equipo").size(13))
            .on_press(Message::GoToTeam(project_id.clone()))
            .padding([6, 14]),
        iced::widget::Space::new().width(Length::Fill),
        button(text("→ Validación").size(13))
            .on_press(Message::GoToValidation(project_id.clone()))
            .padding([6, 14]),
    ]
    .align_y(iced::Alignment::Center);

    let content = column![
        heading, guide, stats, filters, btn_row, export_msg, task_list, nav
    ]
    .spacing(16)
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

fn section_header<'a>(name: &'a str, role: &str) -> Element<'a, Message> {
    let label = if role.is_empty() {
        text(name)
            .size(14)
            .color(iced::Color::from_rgb(0.18, 0.24, 0.37))
    } else {
        text(format!("{name}  —  {role}"))
            .size(14)
            .color(iced::Color::from_rgb(0.18, 0.24, 0.37))
    };

    container(label)
        .width(Length::Fill)
        .padding(iced::Padding {
            top: 6.0,
            right: 0.0,
            bottom: 2.0,
            left: 0.0,
        })
        .style(|_| iced::widget::container::Style {
            border: Border {
                width: 0.0,
                color: Color::TRANSPARENT,
                radius: 0.0.into(),
            },
            ..Default::default()
        })
        .into()
}

fn task_row<'a>(task: &'a Task) -> Element<'a, Message> {
    let next_status = match task.status() {
        TaskStatus::Pending => TaskStatus::InProgress,
        TaskStatus::InProgress => TaskStatus::Done,
        TaskStatus::Done => TaskStatus::Blocked,
        TaskStatus::Blocked => TaskStatus::Pending,
    };

    let (priority_color, priority_label) = match task.priority() {
        TaskPriority::Critical => (ERROR_COLOR, "CRÍTICA"),
        TaskPriority::High => (WARNING_COLOR, "ALTA"),
        TaskPriority::Medium => (HINT_COLOR, "MEDIA"),
        TaskPriority::Low => (MUTED_COLOR, "BAJA"),
    };

    let (status_bg, status_label) = match task.status() {
        TaskStatus::Pending => (Color::from_rgb(0.72, 0.72, 0.76), "Pendiente"),
        TaskStatus::InProgress => (ACCENT, "En progreso"),
        TaskStatus::Done => (SUCCESS_COLOR, "Hecho"),
        TaskStatus::Blocked => (ERROR_COLOR, "Bloqueado"),
    };

    let task_id = task.id().clone();
    let project_id = task.project_id().clone();

    let badge = container(text(priority_label).size(10).color(priority_color))
        .padding([2, 5])
        .style(move |_| iced::widget::container::Style {
            border: Border {
                radius: 3.0.into(),
                width: 1.0,
                color: priority_color,
            },
            ..Default::default()
        });

    let status_btn = button(text(status_label).size(11).color(Color::WHITE))
        .on_press(Message::UpdateTaskStatus(task_id.clone(), next_status))
        .padding([3, 8])
        .style(move |_, _| button::Style {
            background: Some(Background::Color(status_bg)),
            text_color: Color::WHITE,
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let delete_btn = button(text("×").size(14).color(MUTED_COLOR))
        .on_press(Message::DeleteTask(task_id, project_id))
        .padding([2, 6])
        .style(|_, _| button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: MUTED_COLOR,
            border: Border::default(),
            ..Default::default()
        });

    let stage_label = text(task.stage().to_string()).size(11).color(MUTED_COLOR);

    container(
        row![
            badge,
            iced::widget::Space::new().width(8),
            text(task.title()).size(13).width(Length::Fill),
            stage_label,
            iced::widget::Space::new().width(8),
            status_btn,
            delete_btn,
        ]
        .align_y(iced::Alignment::Center)
        .spacing(4),
    )
    .width(Length::Fill)
    .padding([4, 8])
    .style(|_| iced::widget::container::Style {
        background: Some(Background::Color(Color::from_rgb(1.0, 1.0, 1.0))),
        border: Border {
            radius: 4.0.into(),
            width: 0.5,
            color: Color::from_rgb(0.88, 0.88, 0.92),
        },
        ..Default::default()
    })
    .into()
}
