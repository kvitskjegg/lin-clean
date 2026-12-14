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
