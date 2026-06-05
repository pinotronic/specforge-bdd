use iced::{
    Background, Border, Color, Element, Length,
    widget::{container, row, text},
};

use crate::ui::{
    message::Message,
    theme::{TOPBAR_BG, TOPBAR_TEXT},
};

#[derive(Debug, Clone)]
pub enum SaveStatus {
    Idle,
    Saved,
}

impl SaveStatus {
    pub fn label(&self) -> &str {
        match self {
            Self::Idle => "",
            Self::Saved => "Guardado ✓",
        }
    }
}

pub fn topbar<'a>(project_name: Option<&str>, status: &'a SaveStatus) -> Element<'a, Message> {
    let title = text("SpecForge BDD")
        .size(18)
        .color(TOPBAR_TEXT)
        .font(iced::Font::MONOSPACE);

    let project_label = project_name
        .map(|n| text(format!("Proyecto: {n}")).size(14).color(TOPBAR_TEXT))
        .unwrap_or_else(|| text("").size(14).color(TOPBAR_TEXT));

    let status_label = text(status.label()).size(13).color(match status {
        SaveStatus::Idle => TOPBAR_TEXT,
        SaveStatus::Saved => Color::from_rgb(0.5, 1.0, 0.6),
    });

    let bar = row![
        title,
        iced::widget::Space::new().width(iced::Length::Fill),
        project_label,
        iced::widget::Space::new().width(iced::Length::Fill),
        status_label
    ]
    .padding(12)
    .spacing(12)
    .align_y(iced::Alignment::Center);

    container(bar)
        .width(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(Background::Color(TOPBAR_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}
