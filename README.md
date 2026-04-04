# niri-workspace-applet

A COSMIC panel applet that displays [niri](https://github.com/YaLTeR/niri) workspaces. Works like the native COSMIC workspace applet but uses niri's IPC protocol instead of the ext-workspace Wayland protocol.

## Features

- Shows workspace buttons on the COSMIC panel (horizontal or vertical layout based on panel position)
- Click to switch workspaces
- Scroll wheel to cycle through workspaces (with wrap-around)
- Visual indicators for focused, active, and urgent workspaces
- Live updates via niri's event stream

## Building

```bash
cargo build --release
```

## Running

The applet requires a running niri session (it reads the `NIRI_SOCKET` environment variable to connect).

```bash
cargo run
```

To use as a panel applet, register it with the COSMIC panel using the APP ID `dev.washkinazy.NiriWorkspaceApplet`.

## Dependencies

- [libcosmic](https://github.com/pop-os/libcosmic) - COSMIC desktop toolkit
- [niri-ipc](https://docs.rs/niri-ipc) - niri compositor IPC types and socket client

## License

GPL-3.0-only
