Name:           cosmic-niri-workspace-applet
# x-release-please-start-version
Version:        0.2.4
# x-release-please-end
Release:        1%{?dist}
Summary:        Niri workspace switcher for the COSMIC panel
# The applet is GPL-3.0-only. The remaining terms cover bundled Rust code.
License:        GPL-3.0-only AND Apache-2.0 AND BSD-2-Clause AND BSD-3-Clause AND CC0-1.0 AND ISC AND MIT AND MPL-2.0 AND Unicode-3.0 AND Unlicense AND Zlib
URL:            https://github.com/washkinazy/cosmic-niri-workspace-applet
Source0:        %{name}-%{version}.tar.gz
Source1:        %{name}-%{version}-vendor.tar.zst

BuildRequires:  cargo
BuildRequires:  gcc
BuildRequires:  desktop-file-utils
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  python3
BuildRequires:  rust
BuildRequires:  zstd
Requires:       cosmic-panel >= 1.12.0
Requires:       libwayland-client%{?_isa}
Requires:       niri >= 26.04

%description
Shows Niri workspaces on the COSMIC panel. Each panel instance displays
workspaces for its own monitor. Select a workspace with a click or cycle
through them with the scroll wheel.

%prep
%autosetup -a 1

%build
cargo build --release --frozen
python3 packaging/cargo-notices.py cargo-notices

%install
install -Dm0755 target/release/niri-workspace-applet %{buildroot}%{_bindir}/niri-workspace-applet
install -Dm0644 data/dev.washkinazy.NiriWorkspaceApplet.desktop \
    %{buildroot}%{_datadir}/applications/dev.washkinazy.NiriWorkspaceApplet.desktop

%check
cargo test --release --frozen
desktop-file-validate %{buildroot}%{_datadir}/applications/dev.washkinazy.NiriWorkspaceApplet.desktop
grep -Fx 'X-CosmicApplet=true' %{buildroot}%{_datadir}/applications/dev.washkinazy.NiriWorkspaceApplet.desktop
grep -Fx 'Exec=niri-workspace-applet' %{buildroot}%{_datadir}/applications/dev.washkinazy.NiriWorkspaceApplet.desktop

%files
%license LICENSE packaging/LICENSE.MIT cargo-notices/
%doc README.md
%{_bindir}/niri-workspace-applet
%{_datadir}/applications/dev.washkinazy.NiriWorkspaceApplet.desktop

%changelog
* Tue Dec 29 2026 Washkinazy <noreply@github.com> - 0.2.1-1
- Initial COPR package, including centered workspace labels and symmetric panel padding
