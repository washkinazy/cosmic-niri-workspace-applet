# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo build              # debug build
cargo build --release    # release build
cargo run                # run (requires NIRI_SOCKET env var from a running niri session)
```

Note: `clippy` is not available on this system (Fedora system cargo, no rustup). Check warnings with `cargo build 2>&1 | grep warning`.

## Architecture

COSMIC panel applet that displays niri compositor workspaces via niri-ipc, replacing the native COSMIC workspace applet (which uses the ext-workspace Wayland protocol that niri doesn't implement).

**Two-thread design:**
- **UI thread**: libcosmic/iced application loop — renders workspace buttons, handles clicks and scroll
- **IPC thread** (`niri_subscription.rs`): blocking thread that connects to niri's Unix socket, fetches initial workspace list, then subscribes to the event stream. Uses `WorkspacesState` to apply delta events. Sends full `Vec<Workspace>` snapshots to the UI via tokio mpsc channel converted to a futures `Stream` consumed by `iced::Subscription::run`

**Workspace activation** uses a separate short-lived `Socket` connection per click (spawned in a detached thread), because the event stream socket is one-way after subscribing.

## Key Dependencies

- `cosmic-applet` (libcosmic from git) — the applet is `cosmic::Application` with `cosmic::applet::run::<App>(())`
- `niri-ipc` 25.11 — `Socket`, `WorkspacesState`, `Request`/`Response`/`Event` types. The `socket` and `state` modules are always compiled (no feature flags needed)

## libcosmic API Notes

These differ from what iced docs or older libcosmic versions show:
- Use `cosmic_applet::widget::button::custom(content)` for buttons (not `iced::widget::button`)
- Button styling via `.class(cosmic_applet::theme::Button::Suggested)` — no `Primary` variant exists
- `autosize` widget requires the `autosize` cargo feature on libcosmic
- `core.applet.autosize_window(content)` is the convenient wrapper (handles limits internally)
- `core.applet.suggested_bounds` is a field, not a method
- `Subscription::run(fn_ptr)` takes a function pointer returning a `Stream`, not a closure
