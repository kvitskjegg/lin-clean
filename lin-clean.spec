Name:           lin-clean
Version:        1.0.0
Release:        0
Summary:        Simple GUI cleaner for openSUSE systems
License:        GPL-3.0-or-later
URL:            https://github.com/REPLACE_ME/lin-clean
Source0:        %{name}-%{version}.tar.gz
BuildArch:      noarch

BuildRequires:  appstream-glib
BuildRequires:  desktop-file-utils
BuildRequires:  hicolor-icon-theme
BuildRequires:  python3

Requires:       python3
Requires:       python3-tk
Requires:       snapper
Requires:       systemd
Requires:       zypper

Recommends:     filelight
Recommends:     flatpak

%description
Lin Clean is a simple desktop utility for openSUSE users who want to free disk
space using a graphical interface instead of manually running cleanup commands.

It can clean zypper package cache, old snapper snapshots, old journald logs,
user cache in ~/.cache, and unused Flatpak data.

%prep
%autosetup

%build
# Nothing to build.

%install
install -Dpm0755 lin-clean.py \
    %{buildroot}%{_bindir}/lin-clean

install -Dpm0644 io.github.linclean.LinClean.desktop \
    %{buildroot}%{_datadir}/applications/io.github.linclean.LinClean.desktop

install -Dpm0644 io.github.linclean.LinClean.metainfo.xml \
    %{buildroot}%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml

install -Dpm0644 io.github.linclean.LinClean.svg \
    %{buildroot}%{_datadir}/icons/hicolor/scalable/apps/io.github.linclean.LinClean.svg

desktop-file-validate \
    %{buildroot}%{_datadir}/applications/io.github.linclean.LinClean.desktop

appstream-util validate-relax --nonet \
    %{buildroot}%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml


desktop-file-validate %{buildroot}%{_datadir}/applications/io.github.linclean.LinClean.desktop
appstream-util validate-relax --nonet %{buildroot}%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml

%files
%{_bindir}/lin-clean
%{_datadir}/applications/io.github.linclean.LinClean.desktop
%{_datadir}/metainfo/io.github.linclean.LinClean.metainfo.xml
%{_datadir}/icons/hicolor/scalable/apps/io.github.linclean.LinClean.svg

%doc README.md
%license LICENSE
