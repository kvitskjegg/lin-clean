Name:           lin-clean
Version:        2.0.0
Release:        0
Summary:        Lightweight and safe system cleaner for openSUSE
License:        GPL-3.0-or-later
URL:            https://github.com/kvitskjegg/lin-clean
Source0:        %{name}-%{version}.tar.gz
Source1:        vendor.tar.xz

BuildRequires:  cargo
BuildRequires:  polkit
BuildRequires:  rust
BuildRequires:  gcc
BuildRequires:  gcc-c++
BuildRequires:  pkgconfig
BuildRequires:  appstream-glib
BuildRequires:  desktop-file-utils
BuildRequires:  hicolor-icon-theme
BuildRequires:  pkgconfig(fontconfig)
BuildRequires:  pkgconfig(freetype2)
BuildRequires:  pkgconfig(xkbcommon)
BuildRequires:  pkgconfig(wayland-client)
BuildRequires:  pkgconfig(xcb)
BuildRequires:  pkgconfig(egl)

Requires:       coreutils
Requires:       polkit
Requires:       snapper
Requires:       systemd
Requires:       zypper
Requires:       libxkbcommon0
Requires:       hicolor-icon-theme
Requires:       xdg-utils

Recommends:     filelight
Recommends:     flatpak
Recommends:     wl-clipboard

%description
Lin Clean is a lightweight, fast, simple and safe system cleaner
for openSUSE, written in Rust using the Slint graphical toolkit.

Lin Clean uses established system tools and respects existing
system maintenance policies without aggressive cleaning methods.

Features:
- Package cache cleanup
- Snapper retention-based snapshot cleanup
- Archived system journal cleanup
- Optional user cache cleanup
- Unused Flatpak runtime cleanup
- Read-only system analysis
- Visual home folder analysis
- Disk usage and reclaimed space reporting
- Live progress and detailed operation logs
- Single Polkit authentication for system cleanup
- Four selectable themes

%prep
%autosetup -a 1

%build
export CARGO_NET_OFFLINE=true
cargo build --release --offline --locked --bins

%install
install -Dpm0755 target/release/lin-clean \
    %{buildroot}%{_bindir}/lin-clean

install -Dpm0755 target/release/lin-clean-helper \
    %{buildroot}%{_libexecdir}/lin-clean-helper

install -Dpm0644 packaging/io.github.linclean.cleanup.policy \
    %{buildroot}%{_datadir}/polkit-1/actions/io.github.linclean.cleanup.policy

install -Dpm0644 io.github.linclean.LinClean.desktop \
    %{buildroot}%{_datadir}/applications/io.github.linclean.LinClean.desktop

install -Dpm0644 io.github.linclean.LinClean.metainfo.xml \
    %{buildroot}%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml

install -Dpm0644 io.github.linclean.LinClean.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.linclean.LinClean.svg

%check
desktop-file-validate \
    %{buildroot}%{_datadir}/applications/io.github.linclean.LinClean.desktop

appstream-util validate-relax --nonet \
    %{buildroot}%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml

%files
%{_bindir}/lin-clean
%attr(0755,root,root) %{_libexecdir}/lin-clean-helper
%attr(0644,root,root) %{_datadir}/polkit-1/actions/io.github.linclean.cleanup.policy
%{_datadir}/applications/io.github.linclean.LinClean.desktop
%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.linclean.LinClean.svg

%doc README.md
%license LICENSE

%changelog
