use iced::{
    Background, Border, Element, Length,
    widget::{button, container, row, text},
};

use crate::ui::{
    message::Message,
    theme::{ACCENT, SUCCESS_COLOR, TOPBAR_BG, TOPBAR_TEXT},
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

pub fn topbar<'a>(
    project_name: Option<&str>,
    status: &'a SaveStatus,
    progress: Option<u8>,
    dark_mode: bool,
) -> Element<'a, Message> {
    let title = text(format!("SpecForge BDD v{}", env!("CARGO_PKG_VERSION")))
        .size(16)
        .color(TOPBAR_TEXT)
        .font(iced::Font::MONOSPACE);

    let project_label = project_name
        .map(|n| text(format!("  {n}")).size(13).color(TOPBAR_TEXT))
        .unwrap_or_else(|| text("").size(13).color(TOPBAR_TEXT));

    let progress_label: Element<'a, Message> = match progress {
        Some(pct) if pct > 0 => {
            let filled = (pct.min(100) / 10) as usize;
            let bar: String = "█".repeat(filled) + &"░".repeat(10 - filled);
            text(format!("{bar} {pct}%"))
                .size(11)
                .font(iced::Font::MONOSPACE)
                .color(ACCENT)
                .into()
        }
        _ => text("").size(11).into(),
    };

    let status_label = text(status.label()).size(12).color(match status {
        SaveStatus::Idle => TOPBAR_TEXT,
        SaveStatus::Saved => SUCCESS_COLOR,
    });

    let theme_icon = if dark_mode { "☀" } else { "🌙" };
    let theme_btn = button(text(theme_icon).size(14).color(TOPBAR_TEXT))
        .on_press(Message::ToggleTheme)
        .style(|_theme, _status| button::Style {
            background: Some(Background::Color(iced::Color::from_rgba(
                1.0, 1.0, 1.0, 0.10,
            ))),
            text_color: TOPBAR_TEXT,
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .padding([4, 10]);

    let bar = row![
        title,
        project_label,
        iced::widget::Space::new().width(Length::Fill),
        progress_label,
        iced::widget::Space::new().width(16),
        status_label,
        iced::widget::Space::new().width(8),
        theme_btn,
    ]
    .padding(10)
    .spacing(4)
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
