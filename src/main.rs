mod ui;

fn main() -> iced::Result {
    tracing_subscriber::fmt().init();
    ui::run()
}
