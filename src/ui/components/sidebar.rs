use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, scrollable, text},
};

use specforge_bdd::domain::ids::ProjectId;

use crate::ui::{
    message::Message,
    navigation::Screen,
    theme::{ACCENT, DIVIDER_COLOR, MUTED_COLOR, SIDEBAR_BG, SIDEBAR_TEXT},
};

type StepEntry = (&'static str, fn(ProjectId) -> Message);

pub fn sidebar<'a>(current: &Screen, project_id: Option<&'a ProjectId>) -> Element<'a, Message> {
    let mut items: Vec<Element<'a, Message>> = Vec::new();

    items.push(nav_item("← Inicio", current == &Screen::Home, Message::GoToHome).into());
    items.push(nav_item("+ Nuevo proyecto", false, Message::GoToNewProject).into());
    items.push(
        nav_item(
            "⚙ Ajustes IA",
            current == &Screen::AiSettings,
            Message::GoToAiSettings,
        )
        .into(),
    );

    if let Some(pid) = project_id {
        items.push(divider());

        // Section: Definición
        items.push(section_label("— Definición —"));
        let definition_steps: &[StepEntry] = &[
            ("Información", |id| Message::GoToProjectInfo(id)),
            ("Actores", |id| Message::GoToActors(id)),
            ("Funcionalidades", |id| Message::GoToFeatures(id)),
        ];
        for (label, make_msg) in definition_steps {
            let active = is_step_active(current, label);
            let msg = make_msg(pid.clone());
            items.push(step_item(label, active, msg).into());
        }

        items.push(divider());

        // Section: Análisis y diseño
        items.push(section_label("— Análisis y diseño —"));
        let analysis_steps: &[StepEntry] = &[
            ("Análisis", |id| Message::GoToAnalysis(id)),
            ("Diseño", |id| Message::GoToDesign(id)),
        ];
        for (label, make_msg) in analysis_steps {
            let active = is_step_active(current, label);
            let msg = make_msg(pid.clone());
            items.push(step_item(label, active, msg).into());
        }

        items.push(divider());

        // Section: Especificación
        items.push(section_label("— Especificación —"));
        let spec_steps: &[StepEntry] = &[
            ("Escenarios", |id| Message::GoToScenarioReview(id)),
            ("Formal Z", |id| Message::GoToFormalSpec(id)),
        ];
        for (label, make_msg) in spec_steps {
            let active = is_step_active(current, label);
            let msg = make_msg(pid.clone());
            items.push(step_item(label, active, msg).into());
        }

        items.push(divider());

        // Section: Construcción
        items.push(section_label("— Construcción —"));
        let build_steps: &[StepEntry] = &[("Plan TDD", |id| Message::GoToTddPlan(id))];
        for (label, make_msg) in build_steps {
            let active = is_step_active(current, label);
            let msg = make_msg(pid.clone());
            items.push(step_item(label, active, msg).into());
        }

        items.push(divider());

        // Section: Proceso
        items.push(section_label("— Proceso —"));
        let process_steps: &[StepEntry] = &[
            ("Equipo", |id| Message::GoToTeam(id)),
            ("Tareas", |id| Message::GoToTasks(id)),
            ("Validación", |id| Message::GoToValidation(id)),
            ("Auditoría", |id| Message::GoToAudit(id)),
            ("Implementación", |id| Message::GoToDeployment(id)),
        ];
        for (label, make_msg) in process_steps {
            let active = is_step_active(current, label);
            let msg = make_msg(pid.clone());
            items.push(step_item(label, active, msg).into());
        }
    }

    let col = column(items).spacing(2).padding(8);

    container(scrollable(col).height(Length::Fill))
        .width(200)
        .height(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(Background::Color(SIDEBAR_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}

#[allow(clippy::match_like_matches_macro)]
fn is_step_active(screen: &Screen, label: &str) -> bool {
    match (screen, label) {
        (Screen::ProjectInfo(_), "Información") => true,
        (Screen::Actors(_), "Actores") => true,
        (Screen::Features(_), "Funcionalidades") => true,
        (Screen::Rules(_, _), "Funcionalidades") => true,
        (Screen::ScenarioReview(_), "Escenarios") => true,
        (Screen::TddPlan(_), "Plan TDD") => true,
        (Screen::FormalSpec(_), "Formal Z") => true,
        (Screen::Team(_), "Equipo") => true,
        (Screen::Analysis(_), "Análisis") => true,
        (Screen::Design(_), "Diseño") => true,
        (Screen::Tasks(_), "Tareas") => true,
        (Screen::Validation(_), "Validación") => true,
        (Screen::Audit(_), "Auditoría") => true,
        (Screen::Deployment(_), "Implementación") => true,
        _ => false,
    }
}

fn nav_item<'a>(label: &'a str, active: bool, msg: Message) -> button::Button<'a, Message> {
    let bg = if active { ACCENT } else { SIDEBAR_BG };
    button(text(label).color(SIDEBAR_TEXT).size(14))
        .on_press(msg)
        .width(Length::Fill)
        .style(move |_theme, _status| button::Style {
            background: Some(Background::Color(bg)),
            text_color: SIDEBAR_TEXT,
            border: Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .padding([8, 12])
}

fn step_item<'a>(label: &'a str, active: bool, msg: Message) -> button::Button<'a, Message> {
    let (fg, bg) = if active {
        (SIDEBAR_TEXT, ACCENT)
    } else {
        (MUTED_COLOR, SIDEBAR_BG)
    };
    button(text(label).color(fg).size(13))
        .on_press(msg)
        .width(Length::Fill)
        .style(move |_theme, _status| button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                radius: 5.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .padding([6, 16])
}

fn section_label<'a>(label: &'a str) -> Element<'a, Message> {
    container(text(label).size(10).color(MUTED_COLOR))
        .width(Length::Fill)
        .padding([4, 8])
        .into()
}

fn divider<'a>() -> Element<'a, Message> {
    #[allow(clippy::type_complexity)]
    container(text(""))
        .width(Length::Fill)
        .height(1)
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(DIVIDER_COLOR)),
            ..Default::default()
        })
        .into()
}
