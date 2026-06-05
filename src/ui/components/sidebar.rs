use iced::{
    Background, Border, Element, Length,
    widget::{button, column, container, text},
};

use crate::ui::{
    message::Message,
    navigation::Screen,
    theme::{ACCENT, SIDEBAR_BG, SIDEBAR_TEXT},
};

pub fn sidebar<'a>(current: &Screen) -> Element<'a, Message> {
    let items: Vec<Element<'a, Message>> = vec![
        nav_item("Inicio", current == &Screen::Home, Message::GoToHome).into(),
        nav_item("+ Nuevo proyecto", false, Message::GoToNewProject).into(),
    ];

    let col = column(items).spacing(4).padding(8);

    container(col)
        .width(200)
        .height(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(Background::Color(SIDEBAR_BG)),
            border: Border::default(),
            ..Default::default()
        })
        .into()
}

fn nav_item<'a>(label: &'a str, active: bool, msg: Message) -> button::Button<'a, Message> {
    let bg = if active { ACCENT } else { SIDEBAR_BG };
    let fg = SIDEBAR_TEXT;

    button(text(label).color(fg).size(14))
        .on_press(msg)
        .width(Length::Fill)
        .style(move |_theme, _status| button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                radius: 6.0.into(),
                ..Default::default()
            },
            ..Default::default()
        })
        .padding([8, 12])
}
