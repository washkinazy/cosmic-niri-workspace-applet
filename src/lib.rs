mod app;
mod config;
mod config_subscription;
mod niri_subscription;

pub fn run() -> cosmic_applet::iced::Result {
    app::run()
}
