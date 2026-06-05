use iced::{
    Element, Length,
    widget::{column, row, text},
};

use crate::ui::{
    message::Message,
    theme::{ACCENT, HINT_COLOR, MUTED_COLOR},
};

pub fn progress_card<'a>(percent: u8, next_action: &'a str) -> Element<'a, Message> {
    let pct = percent.min(100) as usize;
    let filled = pct / 5;
    let empty = 20usize.saturating_sub(filled);
    let bar: String = "\u{2588}".repeat(filled) + &"\u{2591}".repeat(empty);

    column![
        row![
            text("Avance")
                .size(11)
                .color(MUTED_COLOR)
                .width(Length::Fill),
            text(format!("{pct}%")).size(11).color(ACCENT),
        ]
        .align_y(iced::Alignment::Center),
        text(bar).size(11).font(iced::Font::MONOSPACE).color(ACCENT),
        text(next_action).size(11).color(HINT_COLOR),
    ]
    .spacing(3)
    .into()
}
