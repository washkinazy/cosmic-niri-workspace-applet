use cosmic_applet::iced::{Subscription, stream};
use futures::{SinkExt, StreamExt, channel::mpsc};
use notify::{Event, EventKind, Watcher};

use crate::config::{self, AppConfig};

pub fn watch_config() -> Subscription<AppConfig> {
    Subscription::run(create_stream)
}

fn create_stream() -> impl futures::Stream<Item = AppConfig> {
    stream::channel(1, |mut output: mpsc::Sender<AppConfig>| async move {
        let Some(path) = config::config_path() else {
            return;
        };
        let Some(parent) = path.parent() else {
            return;
        };
        if let Err(error) = std::fs::create_dir_all(parent) {
            tracing::warn!(%error, "Could not create Niri applet config directory");
            return;
        }

        let (mut sender, mut changes) = mpsc::channel(1);
        let watched_path = path.clone();
        let watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            if let Ok(event) = event
                && matches!(event.kind, EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_))
                && event.paths.contains(&watched_path)
            {
                let _ = sender.try_send(());
            }
        });
        let watcher = watcher.and_then(|mut watcher| {
            watcher.watch(parent, notify::RecursiveMode::NonRecursive)?;
            Ok(watcher)
        });
        let _watcher = match watcher {
            Ok(watcher) => watcher,
            Err(error) => {
                tracing::warn!(%error, "Could not watch Niri applet config");
                return;
            }
        };

        loop {
            match config::load(&path) {
                Ok(config) => {
                    if output.send(config).await.is_err() {
                        break;
                    }
                }
                Err(error) => tracing::warn!(%error, "Could not read Niri applet config"),
            }
            if changes.next().await.is_none() {
                break;
            }
        }
    })
}
