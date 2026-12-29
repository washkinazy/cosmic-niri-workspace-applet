use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use cosmic_applet::iced::{Subscription, stream};
use futures::{SinkExt, channel::mpsc};
use niri_ipc::socket::SOCKET_PATH_ENV;
use niri_ipc::state::{EventStreamStatePart, WorkspacesState};
use niri_ipc::{Action, Event, Reply, Request, Response, Workspace, WorkspaceReferenceArg};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::time::{sleep, timeout};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);
const RETRY_DELAY: Duration = Duration::from_secs(1);

#[derive(Debug, Clone)]
pub enum NiriUpdate {
    Workspaces(Vec<Workspace>),
    Disconnected,
}

pub fn niri_workspaces() -> Subscription<NiriUpdate> {
    Subscription::run(create_stream)
}

fn create_stream() -> impl futures::Stream<Item = NiriUpdate> {
    stream::channel(8, |mut output: mpsc::Sender<NiriUpdate>| async move {
        let Ok(path) = socket_path() else {
            tracing::info!("NIRI_SOCKET is unavailable; waiting for a Niri session");
            let _ = output.send(NiriUpdate::Disconnected).await;
            // A process's inherited environment cannot gain a socket path later.
            std::future::pending::<()>().await;
            return;
        };

        let mut reported_error = false;
        loop {
            let connection = request(&path, Request::EventStream).await;
            let error = match connection {
                Ok(mut reader) => {
                    reported_error = false;
                    let mut state = WorkspacesState::default();
                    let mut line = String::new();
                    loop {
                        line.clear();
                        match reader.read_line(&mut line).await {
                            Ok(0) => break io::Error::from(io::ErrorKind::UnexpectedEof),
                            Ok(_) => {}
                            Err(error) => break error,
                        }
                        let Ok(event) = serde_json::from_str(&line) else {
                            // Newer Niri versions can introduce unrelated event kinds.
                            continue;
                        };
                        if apply_workspace_event(&mut state, event) {
                            let mut workspaces: Vec<_> = state.workspaces.values().cloned().collect();
                            workspaces.sort_by_key(|ws| (ws.idx, ws.id));
                            if output.send(NiriUpdate::Workspaces(workspaces)).await.is_err() {
                                return;
                            }
                        }
                    }
                }
                Err(error) => error,
            };

            if !reported_error {
                tracing::warn!(%error, "Niri workspace connection lost");
                if output.send(NiriUpdate::Disconnected).await.is_err() {
                    return;
                }
                reported_error = true;
            }
            sleep(RETRY_DELAY).await;
        }
    })
}

fn apply_workspace_event(state: &mut WorkspacesState, event: Event) -> bool {
    match &event {
        Event::WorkspacesChanged { .. } => {}
        Event::WorkspaceActivated { id, .. } | Event::WorkspaceUrgencyChanged { id, .. }
            if state.workspaces.contains_key(id) => {}
        _ => return false,
    }
    state.apply(event);
    true
}

fn socket_path() -> io::Result<PathBuf> {
    std::env::var_os(SOCKET_PATH_ENV)
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "NIRI_SOCKET is not set"))
}

async fn request(path: &Path, request: Request) -> io::Result<BufReader<UnixStream>> {
    timeout(REQUEST_TIMEOUT, async {
        let mut socket = UnixStream::connect(path).await?;
        let mut body = serde_json::to_vec(&request)?;
        body.push(b'\n');
        socket.write_all(&body).await?;
        socket.shutdown().await?;

        let mut reader = BufReader::new(socket);
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        match serde_json::from_str::<Reply>(&line)? {
            Ok(Response::Handled) => Ok(reader),
            Ok(other) => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("unexpected Niri reply: {other:?}"),
            )),
            Err(error) => Err(io::Error::other(error)),
        }
    })
    .await?
}

pub async fn activate_workspace(id: u64) -> Result<(), String> {
    let action = Request::Action(Action::FocusWorkspace {
        reference: WorkspaceReferenceArg::Id(id),
    });
    let path = socket_path().map_err(|error| error.to_string())?;
    request(&path, action)
        .await
        .map(|_| ())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_workspace_delta_does_not_panic_or_publish() {
        let mut state = WorkspacesState::default();
        assert!(!apply_workspace_event(
            &mut state,
            Event::WorkspaceActivated { id: 9, focused: true }
        ));
    }
}
