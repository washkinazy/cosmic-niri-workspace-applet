const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> cosmic_applet::iced::Result {
    tracing_subscriber::fmt::init();
    tracing::info!("Starting niri workspace applet v{VERSION}");
    niri_workspace_applet::run()
}
