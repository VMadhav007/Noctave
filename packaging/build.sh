#!/bin/sh
# Build from the checkout without installing or changing system services.
set -eu
cd "$(dirname "$0")/.."
test "$(dpkg --print-architecture)" = amd64 || { echo 'This package targets amd64.' >&2; exit 1; }
cargo build --release --offline --locked -j1
version=$(awk -F'"' '/^version = /{print $2;exit}' Cargo.toml)
out=target/dist
mkdir -p "$out"
stage=$(mktemp -d target/pkg.XXXXXXXX)
trap 'rm -rf -- "$stage"' EXIT
root="$stage/package"
app="$root/usr/lib/noctave"
install -Dm755 target/release/noctave "$app/noctave"
install -Dm644 assets/BBHHegarty-Regular.ttf "$app/assets/BBHHegarty-Regular.ttf"
install -Dm644 assets/BBHHegarty-OFL.txt "$app/assets/BBHHegarty-OFL.txt"
install -Dm644 assets/Anton-Regular.ttf "$app/assets/Anton-Regular.ttf"
install -Dm644 assets/Anton-OFL.txt "$app/assets/Anton-OFL.txt"
install -m644 assets/Prompt-* assets/PTSerif-* "$app/assets/"
install -Dm644 assets/noctave.png "$root/usr/share/icons/hicolor/256x256/apps/noctave.png"
mkdir -p "$root/DEBIAN" "$root/usr/bin" "$root/usr/share/applications"
ln -s ../lib/noctave/noctave "$root/usr/bin/noctave"
cat > "$root/DEBIAN/control" <<EOF
Package: noctave
Version: $version
Architecture: amd64
Section: sound
Priority: optional
Maintainer: Noctave contributors <noreply@users.noreply.github.com>
Depends: libc6 (>= 2.39), libgcc-s1, libgtk-4-1, libglib2.0-0t64 | libglib2.0-0, libjson-c5, libfontconfig1, libcairo2, libpango-1.0-0, libpangocairo-1.0-0, libgdk-pixbuf-2.0-0, curl, ca-certificates
Recommends: fonts-noto-core
Description: Noctave kinetic lyrics display
 Native GTK desktop lyrics with MPRIS playback controls and local LRC support.
EOF
cat > "$root/usr/share/applications/noctave.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Noctave
Comment=Display synchronized lyrics for desktop music players
Exec=noctave
Icon=noctave
Terminal=false
Categories=AudioVideo;Audio;Music;
EOF
dpkg-deb --root-owner-group --build "$root" "$out/noctave_${version}_amd64.deb"

# Keep the icon discoverable without installing files system-wide.
portable="$stage/portable/noctave"
mkdir -p "$portable/share"
cp -r "$app" "$portable/lib"
cp -r "$root/usr/share/icons" "$portable/share/"
cat > "$portable/noctave" <<'LAUNCHER'
#!/bin/sh
set -eu
base=$(dirname "$(readlink -f "$0")")
export XDG_DATA_DIRS="$base/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "$base/lib/noctave" "$@"
LAUNCHER
chmod 755 "$portable/noctave"
tar -C "$stage/portable" -czf "$out/noctave-${version}-linux-amd64.tar.gz" noctave
(cd "$out" && sha256sum "noctave_${version}_amd64.deb" "noctave-${version}-linux-amd64.tar.gz" > SHA256SUMS)
