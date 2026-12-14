# Lin Clean

**Lightweight. Fast. Simple. Safe.**

![Version](https://img.shields.io/badge/version-2.0.0-blue)
![Rust](https://img.shields.io/badge/Rust-Slint-orange)
![openSUSE](https://img.shields.io/badge/openSUSE-supported-73BA25)
![License](https://img.shields.io/badge/license-GPL--3.0-green)

Lin Clean is a lightweight graphical system cleaner for openSUSE, built with Rust and the Slint UI toolkit.

Designed for users who want a clean and well-maintained Linux system without unnecessary complexity or aggressive cleaning methods.

## Screenshots

| Main window | System analysis |
|---|---|
| ![](screenshots/main.png) | ![](screenshots/analysis.png) |
| **Home folder analysis** | **Cleanup results** |
| ![](screenshots/folders.png) | ![](screenshots/results.png) |

## Download & Installation

### Recommended — openSUSE RPM packages

Prebuilt packages are available through the openSUSE Build Service.

**[Download and install Lin Clean](https://software.opensuse.org/download.html?project=home%3Abjarte_k&package=lin-clean)**

Select your openSUSE distribution and follow the installation instructions.

| Distribution | Architecture |
|---|---|
| openSUSE Tumbleweed | x86_64, i586 |
| openSUSE Slowroll | x86_64, i586 |
| openSUSE Leap 16.1 | x86_64, aarch64 |
| openSUSE Leap 16.0 | x86_64, aarch64 |

All eight OBS build targets have passed successfully for version 2.0.0.

If you already have the Linux Desktop Tools repository enabled, simply run:

```bash
sudo zypper install lin-clean
```

### Source code

Source archives are available on the [GitHub Releases](https://github.com/kvitskjegg/lin-clean/releases) page.

## Features

### System cleanup

- Clean Zypper package and repository caches.
- Clean old Snapper snapshots according to existing retention policies.
- Clean archived system journal logs older than seven days.
- Optional user cache cleanup.
- Remove unused Flatpak runtimes.

### System analysis

- Disk usage overview.
- Read-only system analysis before cleanup.
- Visual home directory analysis.
- Folder size indicators.
- File manager and Filelight integration.
- Before and after disk usage comparison.

### User interface

- Modern Rust/Slint interface.
- Four selectable themes: Green, Purple, Light and Black.
- Persistent theme settings.
- Clear confirmation dialogs.
- Live progress indicators.
- Detailed cleanup results.
- Operation log with clipboard support.
- Responsive interface during background operations.

## Safety by design

Lin Clean follows a conservative approach to system maintenance.

- No aggressive cleaning methods.
- No intentional removal of personal documents.
- No manual deletion of individual system snapshots.
- No automatic modification of system configuration.
- No permanent administrator privileges.
- No password storage.
- No automatic background cleanup.
- Potentially disruptive cleanup options are disabled by default.

System maintenance is performed using established Linux tools, including Zypper, Snapper, journalctl and Flatpak.

Administrator operations are handled by a dedicated, restricted helper using Polkit, requiring only one authentication per system cleanup.

The graphical application itself runs with normal user privileges.

Lin Clean is designed to minimize risk while keeping the user informed and in control.

## Technology

- **Language:** Rust
- **GUI toolkit:** Slint
- **Authentication:** Polkit
- **Packaging:** RPM / openSUSE Build Service
- **Display support:** Wayland and X11

## Building from source

Make sure you have a compatible Rust toolchain, Cargo and the required native development libraries installed.

```bash
git clone https://github.com/kvitskjegg/lin-clean.git
cd lin-clean
cargo build --release --locked --bins
```

Install the privileged helper:

```bash
sudo install -D -o root -g root -m 0755 \
    target/release/lin-clean-helper \
    /usr/libexec/lin-clean-helper
```

Install the Polkit policy:

```bash
sudo install -D -o root -g root -m 0644 \
    packaging/io.github.linclean.cleanup.policy \
    /usr/share/polkit-1/actions/io.github.linclean.cleanup.policy
```

Run the application as a normal user:

```bash
./target/release/lin-clean
```

For most users, installing the prebuilt RPM package is recommended.

## Linux Desktop Tools

Lin Clean is part of the Linux Desktop Tools collection — a family of lightweight graphical utilities designed to make everyday Linux tasks easier.

- [Zypper GUI](https://github.com/kvitskjegg/zypper-gui) — Package management
- [Alien GUI](https://github.com/kvitskjegg/alien-gui) — Package conversion
- [Plocate GUI](https://github.com/kvitskjegg/plocate-gui) — File search
- [Systeminfo](https://github.com/kvitskjegg/systeminfo) — System information

Visit the [Linux Desktop Tools website](https://linuxdesktoptools.rf.gd/) for more information.

## Links

- [Official website](https://linuxdesktoptools.rf.gd/)
- [openSUSE Build Service](https://build.opensuse.org/package/show/home:bjarte_k/lin-clean)
- [Downloads](https://software.opensuse.org/download.html?project=home%3Abjarte_k&package=lin-clean)
- [GitHub Releases](https://github.com/kvitskjegg/lin-clean/releases)
- [Report an issue](https://github.com/kvitskjegg/lin-clean/issues)

## License

Lin Clean is free and open-source software licensed under the GNU General Public License, version 3 or later.

Copyright © 2026 Bjarte Kaldestad.

---

**Linux Desktop Tools — Making everyday Linux tasks simpler.**
# Lin Clean 2.0.0

Safe system cleaner for openSUSE — Linux Desktop Tools.

Copyright (C) 2026 Bjarte Kaldestad. GPL-3.0-or-later.

## Build and run

Requires Rust/Cargo, a working Slint Linux build environment and the usual openSUSE system tools. Run as a regular desktop user, never as root.

```sh
cargo build --release --bins
sudo install -D -o root -g root -m 0755 target/release/lin-clean-helper /usr/libexec/lin-clean-helper
sudo install -D -o root -g root -m 0644 packaging/io.github.linclean.cleanup.policy /usr/share/polkit-1/actions/io.github.linclean.cleanup.policy
./target/release/lin-clean
```

The first build downloads Cargo dependencies. System cleanup requires pkexec and a working Polkit authentication agent. Zypper, Snapper, journalctl, Flatpak and Filelight are detected separately. Flatpak cleanup is restricted to the user installation. User cache cleanup is optional and should only be performed with other applications closed.

The Before/After numbers refer to the root filesystem as reported by df, not a sum of deleted files. Btrfs shared blocks and asynchronous deletion can affect results. Home and snapshot sizes are informational only. The root snapshot size may be unavailable to an ordinary user.

Alpha 2 adds a centered confirmation panel, an animated activity indicator, operation-based progress, a result panel, themed checkboxes and descending Home folder sizes. Administrator authentication may be required during privileged operations; the interface does not distinguish the authentication wait from command execution. This source revision has not been compiled in the creation environment. Test refresh and Home analysis first; then test one cleanup option at a time. No automated cleanup is scheduled. Theme selection is stored under XDG_CONFIG_HOME (or ~/.config)/lin-clean/theme.

## Alpha 3

Optional read-only system analysis reports allocated package and user cache sizes; no promised reclaimable total is displayed. Snapshot directory count is informational and may require access; journal and Flatpak reclaimable sizes are deliberately not estimated. Home analysis sorts by numeric allocated size, shows relative bars, and opens folders using Dolphin (or xdg-open). Invalid UTF-8 paths are omitted with a partial-result warning. Copy log uses wl-copy (Wayland), xclip or xsel if installed; manual selection remains available. Cleanup commands and theme are unchanged. This release has not been compiled in the creation environment.


## Alpha 4: single Polkit authorization

The desktop process runs unprivileged. The installed root-owned helper accepts exactly one mask (1–7) for the three fixed system operations, uses absolute executable paths and a cleared child environment, and exits after the batch. The Polkit action requires administrator authentication for active sessions without requesting retained authorization. No sudoers changes or stored passwords are needed. The helper is not setuid. Do not install a helper binary from an untrusted build.

The GUI waits for authorization, then tracks actual per-operation START/DONE events. Child output is logged separately. If authorization is denied or cancelled, missing system results are marked failed; explicitly selected user-only operations still run as the desktop user. If the installed helper or policy is missing, system cleanup options are unavailable until installed and the GUI restarted. The helper must be installed again after rebuilding it. The old three-prompt method is not used as a fallback.

For RPM packaging, install both binaries and the policy as root-owned files (helper mode 0755, policy 0644). The helper path must match the policy. This archive is a test source release, not a complete RPM spec. Compilation and live Polkit testing are still required.
