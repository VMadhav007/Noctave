# Noctave

Noctave shows synchronized lyrics for music playing on your desktop.

Sign in to GitHub, follow the link for your system and open the latest successful **main** run. Under **Artifacts**, download only the ZIP listed below. You can skip the source code and build tools.

### [Windows 10 (1809+) or 11 · x64](https://github.com/VMadhav007/kyomei-verse/actions/workflows/windows.yml)

Download **Noctave-Windows-x64**. Right-click the ZIP, choose **Extract All**, then open `bin\noctave.exe`. Keep the extracted folders together.

### [Ubuntu 24.04+ or Debian 13+ · amd64](https://github.com/VMadhav007/kyomei-verse/actions/workflows/linux.yml)

Download **Noctave-Debian-amd64**. Extract the ZIP, open a terminal in the folder containing the `.deb` and run

```sh
sudo apt install --no-install-recommends ./noctave_*_amd64.deb
```

Open **Noctave** from your applications menu.

### [Other Linux distributions · x86-64](https://github.com/VMadhav007/kyomei-verse/actions/workflows/linux.yml)

Download **Noctave-Linux-x64** and unzip it. On systems with glibc 2.39+, install any missing runtime packages using only the command for your distribution.

| Distribution | Command |
| --- | --- |
| Fedora | `sudo dnf install gtk4 json-c curl ca-certificates` |
| Arch / Manjaro | `sudo pacman -S --needed gtk4 json-c curl ca-certificates` |
| openSUSE Tumbleweed | `sudo zypper install libgtk-4-1 libjson-c5 curl ca-certificates` |

In the folder containing the archive, run

```sh
tar -xzf noctave-*-linux-amd64.tar.gz
./noctave/noctave
```

### First song

Play a song in Spotify or another desktop player. Noctave sends track details to [LRCLIB](https://lrclib.net/) to find lyrics. Press **Ctrl+O** to load a timed `.lrc` file or launch with `--offline` to disable online lookups.

### Uninstall

Close Noctave first. For portable installs, open a terminal in the parent folder of the extracted app. Check the folder name before confirming deletion. Everything inside it will be removed.

| Install | Command |
| --- | --- |
| Windows portable (PowerShell) | `Remove-Item -LiteralPath .\Noctave-Windows-x64 -Recurse -Confirm` |
| Ubuntu / Debian (.deb) | `sudo apt remove noctave` |
| Linux portable | `rm -rI -- ./noctave` |
