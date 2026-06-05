pub mod app_state;
pub mod components;
pub mod message;
pub mod navigation;
pub mod screens;
pub mod theme;

use app_state::AppState;
use iced::Task;

fn app_theme(state: &AppState) -> iced::Theme {
    if state.dark_mode {
        iced::Theme::Dark
    } else {
        iced::Theme::Light
    }
}

pub fn run() -> iced::Result {
    iced::application(
        || (AppState::default(), Task::none()),
        AppState::update,
        AppState::view,
    )
    .title(|_: &AppState| format!("SpecForge BDD v{}", env!("CARGO_PKG_VERSION")))
    .window_size(iced::Size::new(1200.0, 800.0))
    .theme(app_theme)
    .run()
}
