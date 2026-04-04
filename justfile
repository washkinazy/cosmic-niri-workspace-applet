name := "niri-workspace-applet"
appid := "dev.washkinazy.NiriWorkspaceApplet"
prefix := "/usr/local"

build:
    cargo build --release

install: build
    install -Dm0755 target/release/{{name}} {{prefix}}/bin/{{name}}
    install -Dm0644 data/{{appid}}.desktop {{prefix}}/share/applications/{{appid}}.desktop

uninstall:
    rm -f {{prefix}}/bin/{{name}}
    rm -f {{prefix}}/share/applications/{{appid}}.desktop

run:
    cargo run

clean:
    cargo clean
