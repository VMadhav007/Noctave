#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
sh packaging/build.sh
version=$(awk -F'"' '/^version = /{print $2;exit}' Cargo.toml)
out="$PWD/target/dist"
stage=$(mktemp -d "$PWD/target/release-linux.XXXXXXXX")
trap 'rm -rf -- "$stage"' EXIT
app="$stage/Noctave.AppDir"
deb="$out/noctave_${version}_amd64.deb"
dpkg-deb -x "$deb" "$app"
cp "$deb" "$out/Noctave-amd64.deb"
rpmbuild -bb --define "_topdir $stage/rpm" --define "payload $app" \
    --define "app_version $version" packaging/noctave.spec
cp "$stage"/rpm/RPMS/x86_64/noctave-*.rpm "$out/Noctave-x86_64.rpm"
rpm -qpR "$out/Noctave-x86_64.rpm"
rpm -qpR "$out/Noctave-x86_64.rpm" | grep 'libgtk-4.so.1'

cp "$app/usr/share/applications/noctave.desktop" "$app/"
cp assets/noctave.png "$app/"
cp -L /usr/lib/x86_64-linux-gnu/libjson-c.so.5 "$app/usr/lib/"
install -Dm644 /usr/share/doc/libjson-c5/copyright "$app/usr/share/doc/libjson-c5/copyright"
cat > "$app/AppRun" <<'RUN'
#!/bin/sh
base=$(dirname "$(readlink -f "$0")")
export XDG_DATA_DIRS="$base/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
export LD_LIBRARY_PATH="$base/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
exec "$base/usr/bin/noctave" "$@"
RUN
chmod +x "$app/AppRun"
cd "$stage"
curl -fsSL --retry 3 https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage -o appimagetool
curl -fsSL --retry 3 https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-x86_64 -o runtime
sha256sum -c <<'SUMS'
e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03  appimagetool
617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46  runtime
SUMS
chmod +x appimagetool
image="$out/Noctave-x86_64.AppImage"
ARCH=x86_64 ./appimagetool --appimage-extract-and-run --runtime-file "$stage/runtime" "$app" "$image"
"$image" --appimage-extract-and-run --poster --snapshot preview.png
test -s preview.png
