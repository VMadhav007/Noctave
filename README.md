# Noctave

Follow synchronized lyrics and control your desktop music player from one window on Linux and Windows.

**New in [v0.1.4](https://github.com/VMadhav007/Noctave/releases/tag/v0.1.4)** — Spotify seeking on Linux now supports unsigned track lengths. This release also includes Ink and Pulse, a rounded launcher icon, a larger seek handle, and keyboard shortcuts for changing tracks and returning to the start.

## Install

Download **one file** for your 64-bit Intel or AMD computer. No GitHub account or source code needed.

| System | Download | Install |
| --- | --- | --- |
| Windows 10 (1809+) or 11 | [Noctave-Windows-x64.zip](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-Windows-x64.zip) | Choose **Extract All**, then open `bin\noctave.exe`. |
| Ubuntu 24.04+ / Debian 13+ | [Noctave-amd64.deb](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-amd64.deb) | Open with your software installer and click **Install**. |
| Fedora / openSUSE Tumbleweed | [Noctave-x86_64.rpm](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.rpm) | Open with your software installer and click **Install**. |
| [Arch Linux and Manjaro](#arch-linux-and-manjaro) · Other Linux | [Noctave-x86_64.AppImage](https://github.com/VMadhav007/Noctave/releases/latest/download/Noctave-x86_64.AppImage) | In **Properties → Permissions**, allow execution, then double-click. |

Linux builds target glibc 2.39+. The AppImage uses your system’s GTK 4 and curl. If FUSE is unavailable, run `./Noctave-x86_64.AppImage --appimage-extract-and-run` from the download folder.

### Microsoft Store for Windows

Store publication is pending. Once certified, the Microsoft Store web installer will
download the Store-signed package. Until then the portable Windows build below may
be blocked by Smart App Control. The MSIX workflow is for maintainers preparing a
submission. Its output is unsigned and is not a public installer.

### Windows portable

Keep the extracted folders together. To update, extract the new ZIP into a fresh folder.
To remove a portable copy, close Noctave and delete that folder. An installer may also
be available on the [release page](https://github.com/VMadhav007/Noctave/releases).

To check the download, run `Get-FileHash .\Noctave-Windows-x64.zip -Algorithm SHA256`
in PowerShell and compare the hash with `Noctave-Windows-x64.zip.sha256` on the same release.

**Windows security** — The ZIP may contain unsigned binaries. Smart App Control can
block the app or a GTK library, including in local builds. A matching checksum verifies
the download but does not establish publisher trust. Leave security protections enabled.

### Windows “Bad Image” errors

Record the full file path and error code from the dialog. Verify the ZIP hash
as described above and extract the entire archive into a new, empty folder.
Keep the bundled GTK DLLs alongside the executable. Avoid copying DLLs from
Git, another MinGW installation or a DLL download site.

If the dialog names a Windows system file, run `sfc /scannow` in an administrator
terminal. For a Microsoft VC++ runtime file such as `VCRUNTIME140.dll`, repair
the [x64 redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe).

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

- **Windows installer** — Open **Settings → Apps**, select **Noctave**, then **Uninstall**.
- **Ubuntu / Debian** — `sudo apt remove noctave`
- **Fedora** — `sudo dnf remove noctave`
- **openSUSE** — `sudo zypper remove noctave`
- **AppImage** — Delete the downloaded AppImage file. For the Arch instructions above, remove `~/.local/bin/noctave`.

## Submit Noctave to the Microsoft Store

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
With both secrets absent, main distributes the unsigned portable ZIP only.
The ZIP has a separate SHA256 file and is published after the Linux release.
If signing fails, the Windows job fails but Linux can still publish.
Retrying the same commit can add a signed installer and its own checksum.
Pull requests and other branches build unsigned test installers.
Use a new Cargo version and update Cargo.lock for a new release.
Existing release assets are never replaced.
