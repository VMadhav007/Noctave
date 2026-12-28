# Noctave

Follow synchronized lyrics and control your desktop music player from one window on Linux and Windows.

**New in [v0.1.4](https://github.com/VMadhav007/Noctave/releases/tag/v0.1.4)** — Spotify seeking on Linux now supports unsigned track lengths. This release also includes Ink and Pulse, a rounded launcher icon, a larger seek handle, and keyboard shortcuts for changing tracks and returning to the start.

## Install

Download **one file** for your 64-bit Intel or AMD computer. No GitHub account or source code needed.

| System | Download | Install |
| --- | --- | --- |
| Windows 10 (1809+) or 11 | [Noctave-Setup.exe](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-Setup.exe) | Double-click the installer, then open Noctave from Start. |
| Ubuntu 24.04+ / Debian 13+ | [Noctave-amd64.deb](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-amd64.deb) | Open with your software installer and click **Install**. |
| Fedora / openSUSE Tumbleweed | [Noctave-x86_64.rpm](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.rpm) | Open with your software installer and click **Install**. |
| [Arch Linux and Manjaro](#arch-linux-and-manjaro) · Other Linux | [Noctave-x86_64.AppImage](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.AppImage) | In **Properties → Permissions**, allow execution, then double-click. |

Linux builds target glibc 2.39+. The AppImage uses your system’s GTK 4 and curl. If FUSE is unavailable, run `./Noctave-x86_64.AppImage --appimage-extract-and-run` from the download folder.

### Arch Linux and Manjaro

On x86-64, install the runtime dependencies and download the official AppImage. Run these commands again to update it after closing Noctave.

```bash
sudo pacman -Syu --needed gtk4 curl fuse2
mkdir -p "$HOME/.local/bin"
curl -fL https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.AppImage -o "$HOME/.local/bin/noctave"
chmod +x "$HOME/.local/bin/noctave"
"$HOME/.local/bin/noctave"
```

### Ubuntu and Debian

Download the DEB above, then run `sudo apt install ./Noctave-amd64.deb` from the download folder. This also upgrades an existing installation.

## Playback

Start a song in Spotify or another supported desktop player, then open Noctave. Move the pointer to the bottom of the window to reveal the controls. Click anywhere on the progress bar or drag the handle and release to seek. The time display previews your target while you drag.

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

Noctave sends track details to [LRCLIB](https://lrclib.net/) for synchronized lyrics. Use `--offline` to disable online lookups. To try the included lyrics from a source checkout, run `cargo run --release -- --offline --lrc src/afterglow.lrc` and press Space. In standalone LRC mode, the controls move through the lyrics without playing audio. Previous and next jump between lyric lines.

## Lyric styles

Move the pointer to the top to choose Cover, Poster, Constellation, Space, Pop, Orbit, Aura, Ink, or Pulse. Choose **Ink** for alternating light and dark typography or **Pulse** for rose lyrics, inline symbols, and a moving border. Launch directly with `--ink` or `--pulse`. Both use word timestamps when available and estimate timing from the line otherwise. Add `--reduce-motion` to keep the words synchronized without animated transitions.

## Uninstall

Close Noctave first.

- **Windows** — Open **Settings → Apps**, select **Noctave**, then **Uninstall**.
- **Ubuntu / Debian** — `sudo apt remove noctave`
- **Fedora** — `sudo dnf remove noctave`
- **openSUSE** — `sudo zypper remove noctave`
- **AppImage** — Delete the downloaded AppImage file. For the Arch instructions above, remove `~/.local/bin/noctave`.

### Windows release signing

To publish Windows installers, configure GitHub Actions secrets `WINDOWS_PFX_BASE64`
(a base64-encoded, password-protected PFX with a trusted code-signing key)
and `WINDOWS_PFX_PASSWORD`. Only use an exportable key if your issuer permits
it. Hardware-backed keys require a different signing integration.
Protect main and review workflow changes before merging.

Main verifies installed EXE and DLL signatures before distributing Windows builds.
With both secrets absent, main tests an unsigned installer and discards it.
If signing fails, the Windows job fails but Linux can still publish.
Retrying the same commit can add a signed installer and its own checksum.
Pull requests and other branches build unsigned test installers.
Use a new Cargo version and update Cargo.lock for a new release.
Existing release assets are never replaced.
