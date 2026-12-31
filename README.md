# Noctave

Follow synchronized lyrics, change the look of each line, and control your desktop music player on Windows and Linux.

[![Download for Windows (.exe)](docs/images/download-windows.svg)](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Setup.exe) [![Linux downloads](docs/images/download-linux.svg)](#linux)



https://github.com/user-attachments/assets/fd044b8c-6e37-4d7b-88f6-12adbadc048c


[Playback](#playback) · [Nine lyric styles](#lyric-styles)

## Install

Choose one download for an **Intel or AMD 64-bit** computer. Each guide includes removal instructions. Close Noctave before updating or uninstalling.

| System | Direct download · v0.1.8 | Guide |
| --- | --- | --- |
| Windows 10 (1809+) and 11 | [Installer (.exe)](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Setup.exe) · [Portable (.zip)](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Windows-x64.zip) | [Windows](#windows) |
| Ubuntu 24.04+ and Debian 13+ | [DEB](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-amd64.deb) | [APT](#ubuntu-and-debian) |
| Fedora | [RPM](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.rpm) | [DNF](#fedora) |
| openSUSE Tumbleweed | [RPM](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.rpm) | [Zypper](#opensuse-tumbleweed) |
| Arch Linux and Manjaro | [AppImage](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.AppImage) | [Arch and Manjaro](#arch-linux-and-manjaro) |
| Other Linux distributions | [AppImage](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.AppImage) | [AppImage](#other-linux-distributions) |

[All releases](https://github.com/VMadhav007/Noctave/releases) · [Linux checksums](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/SHA256SUMS)

## Windows

> [!IMPORTANT]
> Both Windows downloads are unsigned. Windows Security may block Noctave or a bundled DLL. Keep security protections enabled. See [Windows troubleshooting](#windows-troubleshooting) if this happens.

### Windows installer

1. Download [Noctave-Setup.exe](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Setup.exe) and run it.
2. Follow the setup wizard. The default location is `%LOCALAPPDATA%\Programs\Noctave`.
3. Open **Noctave** from the Start menu.

**Update** by running the newer installer in the same location. **Uninstall** from **Settings → Apps → Installed apps** (Windows 11) or **Apps & features** (Windows 10). Select **Noctave → Uninstall**.

### Windows portable

1. Download [Noctave-Windows-x64.zip](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Windows-x64.zip).
2. Right-click the ZIP, choose **Extract All**, and select a new folder.
3. Open `bin\noctave.exe` inside that folder. Keep the entire extracted folder together.

**Update** by extracting the new ZIP into a fresh folder. **Remove** by deleting the extracted folder.

### Windows troubleshooting

If **Bad Image** names `libglib-2.0-0.dll` with status `0xc0e90002` and Windows reports that part of the app was blocked, check **Windows Security → Protection history**. Reinstalling the same unsigned files may trigger the same block. Avoid downloading replacement DLLs.

To check for a damaged download, open PowerShell in the download folder and run the command for your file.

```powershell
Get-FileHash .\Noctave-Setup.exe -Algorithm SHA256
Get-FileHash .\Noctave-Windows-x64.zip -Algorithm SHA256
```

Compare the result with the [installer checksum](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Setup.exe.sha256) or [ZIP checksum](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Windows-x64.zip.sha256). If they differ, discard the file and download it again. A matching hash confirms file integrity only.

## Linux

These builds require glibc 2.39 or newer. Open a terminal in the folder containing your download. For DEB and RPM packages, start **Noctave** from the applications menu or run `noctave`. To update, repeat the install command with the newer package.

### Ubuntu and Debian

[Download Noctave-amd64.deb](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-amd64.deb) and install it with the following command.

```bash
sudo apt install ./Noctave-amd64.deb
```

**Uninstall** with `sudo apt remove noctave`.

### Fedora

[Download Noctave-x86_64.rpm](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.rpm) and install it with the following command.

```bash
sudo dnf install ./Noctave-x86_64.rpm
```

**Uninstall** with `sudo dnf remove noctave`.

### openSUSE Tumbleweed

[Download Noctave-x86_64.rpm](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.rpm) and install it with the following command.

```bash
sudo zypper install ./Noctave-x86_64.rpm
```

**Uninstall** with `sudo zypper remove noctave`.

### Arch Linux and Manjaro

Run this once to install the dependencies and download the latest AppImage for your account. No separate download is needed.

```bash
sudo pacman -S --needed gtk4 curl fuse2 && pkg=$(mktemp) && curl -fL https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.AppImage -o "$pkg" && install -Dm755 "$pkg" "$HOME/.local/bin/noctave" && rm -f "$pkg"
```

**Launch** with `~/.local/bin/noctave`. **Update** by repeating the command above. **Remove** with `rm ~/.local/bin/noctave`.

### Other Linux distributions

Install GTK 4 and curl through your distribution’s package manager. Download the [AppImage](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-x86_64.AppImage) into a folder you want to keep, then run it there.

```bash
chmod +x ./Noctave-x86_64.AppImage
./Noctave-x86_64.AppImage
```

If FUSE is unavailable, use `./Noctave-x86_64.AppImage --appimage-extract-and-run`.

**Update** by replacing the file and making it executable again. **Remove** by deleting the AppImage.

## Playback

Start a song in Spotify or another supported desktop player, then open Noctave. Move the pointer to either the top or bottom of the window to reveal the top bar and playback controls together. Click anywhere on the progress bar or drag the handle and release to seek. The time display previews your target while you drag.

| Shortcut | Action |
| --- | --- |
| Space | Play or pause |
| ← / → | Seek backward or forward five seconds |
| Ctrl+← / Ctrl+→ | Previous or next track |
| Home | Return to the start |
| F11 / Esc | Enter or leave fullscreen / exit fullscreen |
| Ctrl+O | Open a timed LRC file |
| M | Open the appearance menu |

Noctave controls the active player through MPRIS on Linux or the system media session on Windows. The player determines which actions are available. A missing seek handle means the duration or seeking capability is unavailable. Live streams and some browser sessions may restrict seeking.

Noctave sends track details to [LRCLIB](https://lrclib.net/) for synchronized lyrics. Use `--offline` to disable online lookups. To follow a local lyrics file, press **Ctrl+O**, choose an LRC file, and press **Space**. In standalone LRC mode, the controls move through the lyrics without playing audio. Previous and next jump between lyric lines.

## Lyric styles

Move the pointer to the top to choose Cover, Poster, Constellation, Space, Pop, Orbit, Aura, Ink, or Pulse. Choose **Ink** for alternating light and dark typography or **Pulse** for rose lyrics, inline symbols, and a moving border. Launch directly with `--ink` or `--pulse`. Both use word timestamps when available and estimate timing from the line otherwise. Add `--reduce-motion` to keep the words synchronized without animated transitions.

| Cover | Poster | Constellation |
| --- | --- | --- |
| [![Cover lyric style](docs/images/cover.png)](docs/images/cover.png) | [![Poster lyric style](docs/images/poster.png)](docs/images/poster.png) | [![Constellation lyric style](docs/images/constellation.png)](docs/images/constellation.png) |
| **Space** | **Pop** | **Orbit** |
| [![Space lyric style](docs/images/space.png)](docs/images/space.png) | [![Pop lyric style](docs/images/pop.png)](docs/images/pop.png) | [![Orbit lyric style](docs/images/orbit.png)](docs/images/orbit.png) |
| **Aura** | **Ink** | **Pulse** |
| [![Aura lyric style](docs/images/aura.png)](docs/images/aura.png) | [![Ink lyric style](docs/images/ink.png)](docs/images/ink.png) | [![Pulse lyric style](docs/images/pulse.png)](docs/images/pulse.png) |

[Back to downloads](#install)
