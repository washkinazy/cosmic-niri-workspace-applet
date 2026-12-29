use cosmic_applet::iced::event;
use cosmic_applet::iced::mouse::{self, ScrollDelta};
use cosmic_applet::iced::widget::text::{LineHeight, Wrapping};
use cosmic_applet::iced::widget::{column, row};
use cosmic_applet::iced::{Alignment, Event::Mouse, Length, Subscription};
use cosmic_applet::widget::{button, container, text};
use cosmic_applet::{Element, Task, app, scroll::DiscreteScrollState};
use niri_ipc::Workspace;

use crate::config::{self, AppConfig, DisplayMode};
use crate::config_subscription::watch_config;
use crate::niri_subscription::{NiriUpdate, activate_workspace, niri_workspaces};

pub fn run() -> cosmic_applet::iced::Result {
    cosmic_applet::applet::run::<App>(())
}

struct App {
    core: app::Core,
    config: AppConfig,
    workspaces: Vec<Workspace>,
    scroll: DiscreteScrollState,
    sending: bool,
    queued: Option<u64>,
}

#[derive(Debug, Clone)]
enum Message {
    NiriUpdate(NiriUpdate),
    ConfigChanged(AppConfig),
    Activate(u64),
    ActivationFinished(Result<(), String>),
    WheelScrolled(ScrollDelta),
}

impl cosmic_applet::Application for App {
    type Message = Message;
    type Executor = cosmic_applet::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &'static str = config::APP_ID;

    fn init(core: app::Core, (): Self::Flags) -> (Self, app::Task<Message>) {
        let config = config::config_path()
            .and_then(|path| {
                config::load(&path)
                    .map_err(|error| tracing::warn!(%error, "Could not read Niri applet config"))
                    .ok()
            })
            .unwrap_or_default();
        (
            Self {
                core,
                config,
                workspaces: Vec::new(),
                scroll: DiscreteScrollState::default(),
                sending: false,
                queued: None,
            },
            Task::none(),
        )
    }

    fn core(&self) -> &app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut app::Core {
        &mut self.core
    }

    fn update(&mut self, message: Message) -> app::Task<Message> {
        match message {
            Message::NiriUpdate(NiriUpdate::Workspaces(workspaces)) => self.workspaces = workspaces,
            Message::NiriUpdate(NiriUpdate::Disconnected) => {
                self.workspaces.clear();
                self.queued = None;
            }
            Message::ConfigChanged(config) => self.config = config,
            Message::Activate(id) => return self.activate(id),
            Message::ActivationFinished(result) => {
                if let Err(error) = result {
                    tracing::warn!(%error, "Could not switch Niri workspace");
                }
                self.sending = false;
                if let Some(id) = self.queued.take() {
                    return self.activate(id);
                }
            }
            Message::WheelScrolled(delta) => {
                let delta = self.scroll.update(delta);
                let axis = if delta.y != 0 { delta.y } else { delta.x };
                if axis != 0 {
                    let workspaces = panel_workspaces(&self.workspaces, &self.core.applet.output_name);
                    if let Some(id) = scroll_target(&workspaces, axis > 0) {
                        return self.activate(id);
                    }
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let panel = &self.core.applet;
        let workspaces = panel_workspaces(&self.workspaces, &panel.output_name);
        let (width, height) = panel.suggested_size(true);

        let content: Element<'_, Message> = if workspaces.is_empty() {
            container(panel.text("—"))
                .width(width)
                .height(height)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .into()
        } else {
            let buttons = workspaces.into_iter().map(|ws| {
                let label = match self.config.display_mode {
                    DisplayMode::Numbers if panel.is_horizontal() => {
                        ws.name.clone().unwrap_or_else(|| ws.idx.to_string())
                    }
                    DisplayMode::Numbers => ws.idx.to_string(),
                    DisplayMode::Glyphs if ws.is_active => self.config.glyph_active.clone(),
                    DisplayMode::Glyphs => self.config.glyph_inactive.clone(),
                };

                let label_width = if panel.is_horizontal() {
                    Length::Shrink
                } else {
                    Length::Fixed(width.into())
                };
                // Body text defaults to a 21 px line, taller than an XS panel label.
                let label = text::body(label)
                    .line_height(LineHeight::Relative(1.0))
                    .wrapping(Wrapping::None)
                    .width(label_width)
                    .height(height)
                    .center();
                let style = if ws.is_urgent {
                    cosmic_applet::theme::Button::Destructive
                } else if ws.is_focused {
                    cosmic_applet::theme::Button::Suggested
                } else if ws.is_active {
                    cosmic_applet::theme::Button::Standard
                } else {
                    cosmic_applet::theme::Button::AppletIcon
                };

                button::custom(label)
                    .on_press(Message::Activate(ws.id))
                    .padding(if panel.is_horizontal() { [1, 6] } else { [1, 0] })
                    .class(style)
                    .into()
            });
            if panel.is_horizontal() {
                row(buttons)
                    .spacing(panel.spacing)
                    .align_y(Alignment::Center)
                    .into()
            } else {
                column(buttons)
                    .spacing(panel.spacing)
                    .align_x(Alignment::Center)
                    .into()
            }
        };

        // Keep the first and last buttons clear of the panel edges at zero spacing.
        let padding = if panel.is_horizontal() { [0, 14] } else { [4, 0] };
        panel.autosize_window(container(content).padding(padding)).into()
    }

    fn subscription(&self) -> Subscription<Message> {
        Subscription::batch([
            niri_workspaces().map(Message::NiriUpdate),
            watch_config().map(Message::ConfigChanged),
            event::listen_with(|event, _, _| match event {
                Mouse(mouse::Event::WheelScrolled { delta }) => Some(Message::WheelScrolled(delta)),
                _ => None,
            }),
        ])
    }

    fn style(&self) -> Option<cosmic_applet::iced::theme::Style> {
        Some(cosmic_applet::applet::style())
    }
}

impl App {
    fn activate(&mut self, id: u64) -> app::Task<Message> {
        if !self.workspaces.iter().any(|ws| ws.id == id) {
            return Task::none();
        }
        if self.sending {
            self.queued = Some(id);
            return Task::none();
        }
        self.sending = true;
        Task::perform(activate_workspace(id), |result| {
            cosmic_applet::Action::App(Message::ActivationFinished(result))
        })
    }
}

fn panel_workspaces<'a>(workspaces: &'a [Workspace], panel_output: &str) -> Vec<&'a Workspace> {
    let output = workspaces
        .iter()
        .find(|ws| ws.output.as_deref() == Some(panel_output))
        .or_else(|| workspaces.iter().find(|ws| ws.is_focused))
        .or_else(|| workspaces.first())
        .and_then(|ws| ws.output.as_deref());

    workspaces
        .iter()
        .filter(|ws| ws.output.as_deref() == output)
        .collect()
}

fn scroll_target(workspaces: &[&Workspace], forward: bool) -> Option<u64> {
    let index = workspaces.iter().position(|ws| ws.is_active)?;
    let offset = if forward { 1 } else { workspaces.len() - 1 };
    Some(workspaces[(index + offset) % workspaces.len()].id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace(id: u64, output: &str, active: bool, focused: bool) -> Workspace {
        Workspace {
            id,
            idx: 1,
            name: None,
            output: Some(output.to_owned()),
            is_urgent: false,
            is_active: active,
            is_focused: focused,
            active_window_id: None,
        }
    }

    #[test]
    fn scroll_stays_on_panel_output_and_uses_its_active_workspace() {
        let workspaces = [
            workspace(1, "DP-1", true, true),
            workspace(2, "DP-2", false, false),
            workspace(3, "DP-2", true, false),
            workspace(4, "DP-2", false, false),
        ];
        let visible = panel_workspaces(&workspaces, "DP-2");
        assert_eq!(scroll_target(&visible, true), Some(4));
        assert_eq!(scroll_target(&visible, false), Some(2));
        assert_eq!(panel_workspaces(&workspaces, "")[0].id, 1);
    }

    #[test]
    fn scroll_wraps_at_the_end_of_an_output() {
        let workspaces = [
            workspace(1, "DP-1", false, false),
            workspace(2, "DP-1", true, true),
        ];
        assert_eq!(
            scroll_target(&panel_workspaces(&workspaces, "DP-1"), true),
            Some(1),
        );
        assert_eq!(scroll_target(&[], false), None);
    }
}
