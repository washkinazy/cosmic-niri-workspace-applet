use std::thread;

use cosmic_applet::iced;
use futures::stream;
use niri_ipc::socket::Socket;
use niri_ipc::state::{EventStreamStatePart, WorkspacesState};
use niri_ipc::{Request, Response, Workspace};
use tokio::sync::mpsc as tokio_mpsc;

#[derive(Debug, Clone)]
pub enum NiriUpdate {
    Workspaces(Vec<Workspace>),
}

pub fn niri_workspaces() -> iced::Subscription<NiriUpdate> {
    iced::Subscription::run(create_stream)
}

fn create_stream() -> impl futures::Stream<Item = NiriUpdate> {
    let (tx, rx) = tokio_mpsc::unbounded_channel();

    thread::spawn(move || {
        if let Err(e) = blocking_event_loop(tx) {
            tracing::error!("niri IPC event loop exited: {e}");
        }
    });

    tokio_mpsc_to_stream(rx)
}

fn tokio_mpsc_to_stream(
    rx: tokio_mpsc::UnboundedReceiver<NiriUpdate>,
) -> impl futures::Stream<Item = NiriUpdate> {
    stream::unfold(rx, |mut rx| async move {
        let item = rx.recv().await?;
        Some((item, rx))
    })
}

fn blocking_event_loop(
    tx: tokio_mpsc::UnboundedSender<NiriUpdate>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut socket = Socket::connect()?;

    let reply = socket.send(Request::Workspaces)?;
    match reply {
        Ok(Response::Workspaces(workspaces)) => {
            tx.send(NiriUpdate::Workspaces(workspaces))?;
        }
        Ok(other) => {
            tracing::warn!("unexpected response: {other:?}");
        }
        Err(msg) => {
            return Err(msg.into());
        }
    }

    let mut socket = Socket::connect()?;
    let reply = socket.send(Request::EventStream)?;
    match reply {
        Ok(Response::Handled) => {}
        Ok(other) => {
            tracing::warn!(
                "unexpected EventStream response: {other:?}"
            );
        }
        Err(msg) => {
            return Err(msg.into());
        }
    }

    let mut state = WorkspacesState::default();
    let mut read_event = socket.read_events();

    loop {
        let event =
            read_event().map_err(|e| format!("event read: {e}"))?;
        state.apply(event);

        let mut workspaces: Vec<Workspace> =
            state.workspaces.values().cloned().collect();
        workspaces.sort_by(|a, b| {
            a.output
                .as_deref()
                .cmp(&b.output.as_deref())
                .then(a.idx.cmp(&b.idx))
        });

        if tx.send(NiriUpdate::Workspaces(workspaces)).is_err() {
            break;
        }
    }

    Ok(())
}
