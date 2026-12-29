# Niri Workspaces for COSMIC

A native COSMIC panel applet for **Cosmic Niri Session**. It displays the
workspaces on each panel's monitor, using names when available on horizontal
panels and numbers on vertical panels. Click a workspace to focus it or scroll to cycle within
that monitor. The applet follows Niri's active, focused, and urgent workspace
state and reconnects if its IPC connection drops.

## Build and install

### Fedora RPM

On Fedora 44, Fedora 45, or Rawhide, enable the session's COPR and install the
workspace applet as a separate package.

```sh
sudo dnf copr enable washkinazy/cosmic-niri-session
sudo dnf install cosmic-niri-workspace-applet
```

If you previously installed the applet with `just install-user`, run
`just uninstall-user` from the checkout after installing the RPM so the panel
uses the packaged copy. To remove the RPM, run
`sudo dnf remove cosmic-niri-workspace-applet`.

### From source

On Fedora, install Rust and the Wayland build dependencies.

```sh
sudo dnf install cargo rust libxkbcommon-devel wayland-devel desktop-file-utils just
just build
just install-user
```

The user install puts the binary in `~/.local/bin` and registers
`dev.washkinazy.NiriWorkspaceApplet.desktop` under
`${XDG_DATA_HOME:-$HOME/.local/share}/applications`. Make sure
`~/.local/bin` is on the COSMIC login session's `PATH`. For a system install,
build as your user and then run `sudo just install`.

COSMIC discovers applets through the `X-CosmicApplet=true` key in their
desktop entries. In **COSMIC Settings → Desktop → Panel → Configure panel
applets → Add applet**, select **Niri Workspaces**. The panel launches the
applet over its own Wayland connection. If you reinstall while the applet is
running, remove and re-add it to start the new binary.
[System76 applet guide](https://orbit.system76.com/develop/applet/)

The applet reads `NIRI_SOCKET` from its environment. Cosmic Niri Session
passes it to the panel during startup. The dash placeholder means the
applet has no workspace data for the current session.

Run `just check` to test workspace selection and validate the desktop entry.
Use `just uninstall-user` for a user install or `sudo just uninstall` for a
system install.

For local RPM builds and the release workflow, see
[CONTRIBUTING.md](CONTRIBUTING.md).

## Optional glyph mode

To display glyphs instead of names and numbers, add this to
`~/.config/niri-workspace-applet/config.toml` (under `XDG_CONFIG_HOME` if set).
The applet reloads changes while running.

```toml
display_mode = "glyphs"
glyph_active = "●"
glyph_inactive = "○"
```

## License

GPL-3.0-only.
