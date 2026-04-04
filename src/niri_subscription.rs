use std::thread;
use std::time::Instant;

use cosmic_applet::iced::{stream, Subscription};
use futures::channel::mpsc;
use futures::SinkExt;
use niri_ipc::socket::Socket;
use niri_ipc::state::{EventStreamStatePart, WorkspacesState};
use niri_ipc::{Request, Response, Workspace};

#[derive(Debug, Clone)]
pub enum NiriUpdate {
    Workspaces(Vec<Workspace>),
}

pub fn niri_workspaces() -> Subscription<NiriUpdate> {
    Subscription::run(create_stream)
}

fn create_stream() -> impl futures::Stream<Item = NiriUpdate> {
    stream::channel(50, |mut output: mpsc::Sender<NiriUpdate>| async move {
        let (tx, mut rx) = mpsc::unbounded();

        thread::spawn(move || {
            if let Err(e) = blocking_event_loop(tx) {
                tracing::error!("niri IPC event loop exited: {e}");
            }
        });

        while let Some(update) = futures::StreamExt::next(&mut rx).await
        {
            let _ = output.send(update).await;
        }
    })
}

fn blocking_event_loop(
    tx: mpsc::UnboundedSender<NiriUpdate>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut socket = Socket::connect()?;

    let reply = socket.send(Request::Workspaces)?;
    match reply {
        Ok(Response::Workspaces(workspaces)) => {
            tx.unbounded_send(NiriUpdate::Workspaces(workspaces))?;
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
        let t0 = Instant::now();
        tracing::info!("niri event received: {event:?}");
        state.apply(event);

        let mut workspaces: Vec<Workspace> =
            state.workspaces.values().cloned().collect();
        workspaces.sort_by(|a, b| {
            a.output
                .as_deref()
                .cmp(&b.output.as_deref())
                .then(a.idx.cmp(&b.idx))
        });

        let focused: Vec<_> = workspaces
            .iter()
            .filter(|w| w.is_focused)
            .map(|w| w.idx)
            .collect();
        tracing::info!(
            "sending update (focused: {focused:?}) took {:?}",
            t0.elapsed()
        );

        if tx
            .unbounded_send(NiriUpdate::Workspaces(workspaces))
            .is_err()
        {
            break;
        }
    }

    Ok(())
}
