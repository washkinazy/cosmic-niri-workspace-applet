mod app;
mod config;
mod niri_subscription;

pub fn run() -> cosmic_applet::iced::Result {
    app::run()
}
