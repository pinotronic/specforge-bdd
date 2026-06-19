use iced::{
    Background, Border, Element, Length, Padding,
    widget::{column, container, text},
};

use crate::ui::message::Message;

pub fn help_panel<'a>(title: &'a str, items: &'a [&'a str]) -> Element<'a, Message> {
    let mut col = column![
        text(title)
            .size(13)
            .color(iced::Color::from_rgb(0.18, 0.42, 0.75))
    ]
    .spacing(4);

    for item in items {
        col = col.push(
            text(*item)
                .size(12)
                .color(iced::Color::from_rgb(0.25, 0.35, 0.55)),
        );
    }

    container(col)
        .width(Length::Fill)
        .padding(Padding {
            top: 10.0,
            right: 14.0,
            bottom: 10.0,
            left: 14.0,
        })
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(iced::Color::from_rgba(
                0.88, 0.93, 1.0, 0.55,
            ))),
            border: Border {
                radius: 6.0.into(),
                width: 0.0,
                color: iced::Color::TRANSPARENT,
            },
            ..Default::default()
        })
        .into()
}
