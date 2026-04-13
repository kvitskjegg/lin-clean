# Lin Clean

Lin Clean is a small Tkinter-based GUI cleaner aimed at openSUSE users who prefer a simple desktop tool instead of running cleanup commands manually in a terminal.

## Features

- Clean zypper package cache
- Run snapper number cleanup
- Vacuum old journald logs
- Empty `~/.cache`
- Remove unused Flatpak data
- Show large folders in Home
- Launch Filelight when installed

## Packaging notes

This source tree is prepared for RPM packaging on openSUSE and for publishing through OBS.

## License note

## License
This project is licensed under the GNU General Public License v3.0 or later.
## Local run

```bash
python3 lin-clean.py
```
