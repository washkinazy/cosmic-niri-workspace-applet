use std::time::{Duration, Instant};

use cosmic_applet::applet::cosmic_panel_config::PanelAnchor;
use cosmic_applet::iced::event;
use cosmic_applet::iced::mouse::{self, ScrollDelta};
use cosmic_applet::iced::time;
use cosmic_applet::iced::widget::{column, row};
use cosmic_applet::iced::widget::text::LineHeight;
use cosmic_applet::iced::{Alignment, Event::Mouse, Length, Subscription};
use cosmic_applet::widget::button;
use cosmic_applet::widget::container;
use cosmic_applet::{app, scroll::DiscreteScrollState, Element, Task};
use niri_ipc::{Action, Request, WorkspaceReferenceArg};
use crate::config::{self, AppConfig, DisplayMode};
use crate::config_subscription::watch_config;
use crate::niri_subscription::{niri_workspaces, NiriUpdate};

const REDRAW_BURST: Duration = Duration::from_millis(500);

pub fn run() -> cosmic_applet::iced::Result {
    cosmic_applet::applet::run::<App>(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layout {
    Row,
    Column,
}

struct App {
    core: cosmic_applet::app::Core,
    config: AppConfig,
    workspaces: Vec<niri_ipc::Workspace>,
    layout: Layout,
    scroll: DiscreteScrollState,
    last_workspace_change: Option<Instant>,
}

#[derive(Debug, Clone)]
enum Message {
    NiriUpdate(NiriUpdate),
    ConfigChanged(AppConfig),
    Activate(u64),
    WheelScrolled(ScrollDelta),
    RedrawTick,
}

impl cosmic_applet::Application for App {
    type Message = Message;
    type Executor = cosmic_applet::SingleThreadExecutor;
    type Flags = ();
    const APP_ID: &'static str = config::APP_ID;

    fn init(
        core: cosmic_applet::app::Core,
        _flags: Self::Flags,
    ) -> (Self, app::Task<Self::Message>) {
        let layout = match core.applet.anchor {
            PanelAnchor::Top | PanelAnchor::Bottom => Layout::Row,
            PanelAnchor::Left | PanelAnchor::Right => Layout::Column,
        };

        let app = Self {
            core,
            config: config::load(),
            workspaces: Vec::new(),
            layout,
            scroll: DiscreteScrollState::default(),
            last_workspace_change: None,
        };

        (app, Task::none())
    }

    fn core(&self) -> &cosmic_applet::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic_applet::app::Core {
        &mut self.core
    }

    fn update(
        &mut self,
        message: Self::Message,
    ) -> app::Task<Self::Message> {
        match message {
            Message::NiriUpdate(NiriUpdate::Workspaces(workspaces)) => {
                self.last_workspace_change = Some(Instant::now());
                self.workspaces = workspaces;
            }
            Message::ConfigChanged(c) => {
                self.config = c;
            }
            Message::RedrawTick => {
                if self
                    .last_workspace_change
                    .is_some_and(|t| t.elapsed() >= REDRAW_BURST)
                {
                    self.last_workspace_change = None;
                }
            }
            Message::Activate(id) => {
                std::thread::spawn(move || {
                    if let Err(e) = activate_workspace(id) {
                        tracing::error!(
                            "failed to activate workspace {id}: {e}"
                        );
                    }
                });
            }
            Message::WheelScrolled(delta) => {
                let scroll_delta = self.scroll.update(delta);
                let step = if scroll_delta.y > 0 {
                    1i32
                } else if scroll_delta.y < 0 {
                    -1
                } else {
                    return Task::none();
                };

                if let Some(target_id) = self.scroll_target(step) {
                    return self.update(Message::Activate(target_id));
                }
            }
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let (suggested_size, _padding) =
            self.core.applet.suggested_size(true);

        if self.workspaces.is_empty() {
            return match self.layout {
                Layout::Row => row![].padding(8).into(),
                Layout::Column => column![].padding(8).into(),
            };
        }

        let buttons: Vec<Element<'_, Message>> = self
            .workspaces
            .iter()
            .map(|ws| {
                let label = match self.config.display_mode {
                    DisplayMode::Numbers => ws
                        .name
                        .clone()
                        .unwrap_or_else(|| ws.idx.to_string()),
                    DisplayMode::Glyphs => {
                        if ws.is_focused {
                            self.config.glyph_active.clone()
                        } else {
                            self.config.glyph_inactive.clone()
                        }
                    }
                };

                let content = container(
                    cosmic_applet::widget::text::body(label)
                        .line_height(LineHeight::Relative(1.0)),
                )
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .width(Length::Fixed(f32::from(suggested_size)))
                .height(Length::Fixed(f32::from(suggested_size)));

                let ws_id = ws.id;
                let style = workspace_button_class(ws);

                button::custom(content)
                    .on_press(Message::Activate(ws_id))
                    .padding(4)
                    .class(style)
                    .into()
            })
            .collect();

        let content: Element<'_, Message> = match self.layout {
            Layout::Row => row(buttons)
                .spacing(4)
                .align_y(Alignment::Center)
                .into(),
            Layout::Column => column(buttons)
                .spacing(4)
                .align_x(Alignment::Center)
                .into(),
        };

        self.core.applet.autosize_window(content).into()
    }

    fn subscription(&self) -> Subscription<Message> {
        let mut subs = vec![
            niri_workspaces().map(Message::NiriUpdate),
            watch_config().map(Message::ConfigChanged),
            event::listen_with(|e, _, _| match e {
                Mouse(mouse::Event::WheelScrolled { delta }) => {
                    Some(Message::WheelScrolled(delta))
                }
                _ => None,
            }),
        ];

        if self.last_workspace_change.is_some() {
            subs.push(
                time::every(Duration::from_millis(16))
                    .map(|_| Message::RedrawTick),
            );
        }

        Subscription::batch(subs)
    }

    fn style(&self) -> Option<cosmic_applet::iced::theme::Style> {
        Some(cosmic_applet::applet::style())
    }
}

impl App {
    fn scroll_target(&self, step: i32) -> Option<u64> {
        let focused_idx = self
            .workspaces
            .iter()
            .position(|ws| ws.is_focused)?;

        let len = self.workspaces.len() as i32;
        let target_idx =
            (focused_idx as i32 + step).rem_euclid(len) as usize;

        Some(self.workspaces[target_idx].id)
    }
}

fn activate_workspace(
    id: u64,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut socket = niri_ipc::socket::Socket::connect()?;
    let reply = socket.send(Request::Action(Action::FocusWorkspace {
        reference: WorkspaceReferenceArg::Id(id),
    }))?;
    match reply {
        Ok(_) => Ok(()),
        Err(msg) => Err(msg.into()),
    }
}

fn workspace_button_class(
    ws: &niri_ipc::Workspace,
) -> cosmic_applet::theme::Button {
    if ws.is_focused {
        cosmic_applet::theme::Button::Suggested
    } else if ws.is_urgent {
        cosmic_applet::theme::Button::Destructive
    } else {
        cosmic_applet::theme::Button::AppletIcon
    }
}
