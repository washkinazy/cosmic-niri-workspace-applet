# Working on Niri Workspaces for COSMIC

Use `just check` to run the Rust tests and validate the applet's desktop
entry. Build with `just build`, install with `just install-user`, and
add **Niri Workspaces** in COSMIC Settings. See [README.md](README.md).

- `src/app.rs` renders and switches workspaces on the panel's monitor.
- `src/niri_subscription.rs` reads Niri's event stream and sends focus requests
  on separate IPC connections.
- `src/config.rs` and `src/config_subscription.rs` handle the optional
  display configuration.
- The app ID in the desktop entry and the libcosmic application must match.
  Keep the panel's Wayland connection and Niri's IPC socket separate.
