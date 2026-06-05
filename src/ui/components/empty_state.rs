use iced::{
    Alignment, Background, Border, Element, Length,
    widget::{column, container, text},
};

use crate::ui::{message::Message, theme::MUTED_COLOR};

pub fn empty_state<'a>(label: &'a str, hint: &'a str) -> Element<'a, Message> {
    let content = column![
        text("○").size(28).color(MUTED_COLOR),
        text(label).size(14).color(MUTED_COLOR),
        text(hint).size(12).color(MUTED_COLOR),
    ]
    .spacing(6)
    .align_x(Alignment::Center);

    container(content)
        .width(Length::Fill)
        .padding([24, 16])
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(iced::Color::from_rgba(
                0.55, 0.55, 0.60, 0.06,
            ))),
            border: Border {
                radius: 8.0.into(),
                width: 1.0,
                color: iced::Color::from_rgba(0.55, 0.55, 0.60, 0.20),
            },
            ..Default::default()
        })
        .into()
}
