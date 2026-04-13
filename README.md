# lin-clean
Simple GUI cleaner for openSUSE systems  Lin Clean is a simple desktop utility for openSUSE users who want to free disk space using a graphical interface instead of manually running cleanup commands. It can clean zypper package cache, old snapper snapshots, old journald logs, user cache in ~/.cache, and unused Flatpak data.

## Features

- Clean zypper package cache
- Run snapper number cleanup
- Vacuum old journald logs
- Empty `~/.cache`
- Remove unused Flatpak data
- Show large folders in Home
- Launch Filelight when installed

## License note

## License
This project is licensed under the GNU General Public License v3.0 or later.
## Local run

```bash
python3 lin-clean.py
