# Noctave

Synchronized, animated lyrics for your desktop music player.

## Install

Download **one file** for your 64-bit Intel or AMD computer. No GitHub account or source code needed.

| System | Download | Install |
| --- | --- | --- |
| Windows 10 (1809+) or 11 | [Noctave-Setup.exe](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-Setup.exe) | Double-click the installer, then open Noctave from Start. |
| Ubuntu 24.04+ / Debian 13+ | [Noctave-amd64.deb](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-amd64.deb) | Open with your software installer and click **Install**. |
| Fedora / openSUSE Tumbleweed | [Noctave-x86_64.rpm](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.rpm) | Open with your software installer and click **Install**. |
| Other Linux, including Arch and Manjaro | [Noctave-x86_64.AppImage](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.AppImage) | In **Properties → Permissions**, allow execution, then double-click. |

Linux builds target glibc 2.39+. The AppImage uses your system’s GTK 4 and curl. If FUSE is unavailable, run `./Noctave-x86_64.AppImage --appimage-extract-and-run` from the download folder.

Play a song in Spotify or another desktop player. Noctave sends track details to [LRCLIB](https://lrclib.net/) for lyrics. Press **Ctrl+O** to open a timed `.lrc` file or launch with `--offline` to disable online lookups.

## Lyric styles

Choose **Ink** for alternating light and dark typography or **Pulse** for rose lyrics, inline symbols, and a moving border. Launch directly with `--ink` or `--pulse`. Both use word timestamps when available and estimate timing from the line otherwise. Add `--reduce-motion` to keep the words synchronized without animated transitions.

## Uninstall

Close Noctave first.

- **Windows** — Open **Settings → Apps**, select **Noctave**, then **Uninstall**.
- **Ubuntu / Debian** — `sudo apt remove noctave`
- **Fedora** — `sudo dnf remove noctave`
- **openSUSE** — `sudo zypper remove noctave`
- **AppImage** — Delete the downloaded AppImage file.
