use std::thread;

use cosmic_applet::iced::{stream, Subscription};
use futures::channel::mpsc;
use futures::SinkExt;
use notify::{EventKind, RecommendedWatcher, Watcher};

use crate::config::{self, AppConfig};

pub fn watch_config() -> Subscription<AppConfig> {
    Subscription::run(create_stream)
}

fn create_stream() -> impl futures::Stream<Item = AppConfig> {
    stream::channel(
        10,
        |mut output: mpsc::Sender<AppConfig>| async move {
            let (tx, mut rx) = mpsc::unbounded();

            thread::spawn(move || {
                if let Err(e) = blocking_watch(tx) {
                    tracing::error!(
                        "config watcher exited: {e}"
                    );
                }
            });

            while let Some(cfg) =
                futures::StreamExt::next(&mut rx).await
            {
                let _ = output.send(cfg).await;
            }
        },
    )
}

fn blocking_watch(
    tx: mpsc::UnboundedSender<AppConfig>,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(path) = config::config_path() else {
        return Err("no config path".into());
    };

    let Some(parent) = path.parent().map(|p| p.to_owned()) else {
        return Err("config has no parent dir".into());
    };

    let (notify_tx, notify_rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(
        notify_tx,
        notify::Config::default(),
    )?;
    watcher.watch(
        &parent,
        notify::RecursiveMode::NonRecursive,
    )?;

    for event in notify_rx {
        let event = match event {
            Ok(e) => e,
            Err(e) => {
                tracing::warn!("watch error: {e}");
                continue;
            }
        };

        let dominated_by_config = event.paths.iter().any(|p| {
            matches!(
                p.file_name().and_then(|f| f.to_str()),
                Some("config.toml")
            )
        });

        if !dominated_by_config {
            continue;
        }

        if !matches!(
            event.kind,
            EventKind::Create(_)
                | EventKind::Modify(_)
                | EventKind::Remove(_)
        ) {
            continue;
        }

        let cfg = config::load();
        if tx.unbounded_send(cfg).is_err() {
            break;
        }
    }

    Ok(())
}
