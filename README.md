# Noctave

Follow synchronized lyrics, change the look of each line, and control your desktop music player on Windows and Linux.

[![Download for Windows (.exe)](launch/github/download-windows.svg)](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-Setup.exe) [![Linux downloads](launch/github/download-linux.svg)](#linux)

[Launch film](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-1080p60.mp4) · [Playback](#playback) · [Nine lyric styles](#lyric-styles)

[![Download the Noctave launch film](launch/github/launch-film.png)](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-1080p60.mp4)

[Download the launch film](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/Noctave-1080p60.mp4) · MP4, 1080p60, 80 seconds, 132 MB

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

[All releases](https://github.com/VMadhav007/Noctave/releases) · [Linux checksums](https://github.com/VMadhav007/Noctave/releases/download/v0.1.8/SHA256SUMS) · [Build on Windows](#build-on-windows-with-one-command)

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

Noctave sends track details to [LRCLIB](https://lrclib.net/) for synchronized lyrics. Use `--offline` to disable online lookups. To try the included lyrics from a source checkout, run `cargo run --release -- --offline --lrc src/afterglow.lrc` and press Space. In standalone LRC mode, the controls move through the lyrics without playing audio. Previous and next jump between lyric lines.

## Lyric styles

Move the pointer to the top to choose Cover, Poster, Constellation, Space, Pop, Orbit, Aura, Ink, or Pulse. Choose **Ink** for alternating light and dark typography or **Pulse** for rose lyrics, inline symbols, and a moving border. Launch directly with `--ink` or `--pulse`. Both use word timestamps when available and estimate timing from the line otherwise. Add `--reduce-motion` to keep the words synchronized without animated transitions.

| Cover | Poster | Constellation |
| --- | --- | --- |
| [![Cover lyric style](launch/github/cover.png)](launch/github/cover.png) | [![Poster lyric style](launch/github/poster.png)](launch/github/poster.png) | [![Constellation lyric style](launch/github/constellation.png)](launch/github/constellation.png) |
| **Space** | **Pop** | **Orbit** |
| [![Space lyric style](launch/github/space.png)](launch/github/space.png) | [![Pop lyric style](launch/github/pop.png)](launch/github/pop.png) | [![Orbit lyric style](launch/github/orbit.png)](launch/github/orbit.png) |
| **Aura** | **Ink** | **Pulse** |
| [![Aura lyric style](launch/github/aura.png)](launch/github/aura.png) | [![Ink lyric style](launch/github/ink.png)](launch/github/ink.png) | [![Pulse lyric style](launch/github/pulse.png)](launch/github/pulse.png) |

[Back to downloads](#install)

## Development and publishing

### Build on Windows with one command

[Download the source](https://github.com/VMadhav007/Noctave/archive/refs/heads/main.zip)
and extract it, or clone the repository. Open PowerShell in the folder containing
`Cargo.toml` and run the following command.

```powershell
powershell.exe -NoProfile -File .\build-windows.ps1
```

The script uses WinGet to install MSYS2 if needed, updates the MSYS2 environment
(including existing packages), installs Rust, GCC, GTK 4 and json-c for UCRT64,
then builds in a fresh directory and checks the EXE and DLLs for x64 format. Accept any installation prompts.
If WinGet is unavailable, install [MSYS2](https://www.msys2.org/) first.
For a custom location, append `-MsysRoot "D:\msys64"` to the command.
Open `bin\noctave.exe` inside the portable folder printed at the end of the build.

### Submit Noctave to the Microsoft Store

1. [Register in Partner Center](https://learn.microsoft.com/en-us/windows/apps/publish/whats-new-individual-developer),
   complete verification and reserve a Windows app name using the **MSIX** submission path.
2. In **Product management → Product identity**, copy these values exactly into
   [GitHub Actions repository variables](https://github.com/VMadhav007/Noctave/settings/variables/actions).
   These are public manifest fields. No signing key or Microsoft login is needed in GitHub.

   | Repository variable | Partner Center value |
   | --- | --- |
   | `STORE_PACKAGE_NAME` | Package/Identity/Name |
   | `STORE_PUBLISHER` | Package/Identity/Publisher including the CN= prefix |
   | `STORE_PUBLISHER_DISPLAY_NAME` | Package/Properties/PublisherDisplayName |
   | `STORE_DISPLAY_NAME` | Optional reserved display name if different from Noctave |

3. Open [Windows Store MSIX](https://github.com/VMadhav007/Noctave/actions/workflows/msix.yml)
   and choose **Run workflow** on **main**. Without identity variables, it validates
   a test package and skips artifact upload. A partial configuration fails.
4. Download the **Noctave-Store-x64** artifact from the completed run, extract the ZIP,
   and upload **Noctave-x64.msix** under **Packages** in a new Partner Center submission.
   Version numbers use `1.0.<workflow run number>.0`. Start a new run for each update.
5. Complete the listing, screenshots, privacy disclosures, age ratings, availability and
   certification notes. Explain that `runFullTrust` launches the native Rust/GTK desktop
   process at user privilege, `globalMediaControl` accesses the active media session for
   playback and metadata, and internet access supports lyric lookup through LRCLIB.
   Describe the track metadata sent for lyric searches in the privacy policy.
6. Submit for certification. After publication, add the actual Store listing URL
   (`https://apps.microsoft.com/detail/<Store-ID>`) to the Install section and test
   the [web installer](https://learn.microsoft.com/en-us/windows/apps/distribute-through-store/how-to-use-store-web-installer-for-distribution)
   on a clean Windows machine.

The Store workflow runs independently of Linux and GitHub Releases. It validates
the manifest and runs a snapshot test on unpacked files. Test the installed Store
build separately for playback, lyrics and launch with Smart App Control enabled.

### Standalone Windows installer signing

For standalone Inno Setup installers only, configure GitHub Actions secrets `WINDOWS_PFX_BASE64`
(a base64-encoded, password-protected PFX with a trusted code-signing key)
and `WINDOWS_PFX_PASSWORD`. Only use an exportable key if your issuer permits
it. Hardware-backed keys require a different signing integration.
Protect main and review workflow changes before merging.

Main verifies installed EXE and DLL signatures before distributing signed Windows installers.
Without signing credentials, automation publishes the portable ZIP and retains the unsigned installer as a workflow artifact. The v0.1.8 release also includes that installer as a separate upload.
The ZIP has a separate SHA256 file and is published after the Linux release.
If signing fails, the Windows job fails but Linux can still publish.
Retrying the same commit can add a signed installer and its own checksum.
Pull requests and other branches build unsigned test installers.
Use a new Cargo version and update Cargo.lock for a new release.
Existing release assets are never replaced.
