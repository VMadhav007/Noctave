#!/usr/bin/env bash
# Run from an MSYS2 UCRT64 shell. Keep GTK's bin/lib/share layout relocatable.
set -euo pipefail
cd "$(dirname "$0")/.."
[[ ${MSYSTEM:-} == UCRT64 ]] || { echo "Open an MSYS2 UCRT64 shell first."; exit 1; }
# Keep Git, other MinGW installations and stale Cargo outputs out of the build.
export PATH="$MINGW_PREFIX/bin:/usr/bin:$(cygpath -u "${SYSTEMROOT:-C:/Windows}")/System32"
target=x86_64-pc-windows-gnu
mkdir -p target
build=$(mktemp -d target/windows-build.XXXXXXXX)
trap 'rm -rf -- "$build"' EXIT
cargo build --release --locked --target "$target" --target-dir "$build"
out=$(mktemp -d target/noctave-windows.XXXXXXXX)
mkdir -p "$out/bin/assets" "$out/share/glib-2.0/schemas"
cp "$build/$target/release/noctave.exe" "$out/bin/"
cp assets/BBHHegarty* assets/Anton-* assets/Prompt-* assets/PTSerif-* "$out/bin/assets/"
install -Dm644 assets/noctave.png "$out/share/icons/hicolor/256x256/apps/noctave.png"
cp "$MINGW_PREFIX/share/glib-2.0/schemas/gschemas.compiled" "$out/share/glib-2.0/schemas/"
cp -r "$MINGW_PREFIX/share/licenses" "$out/share/"
for dir in etc/fonts share/icons/Adwaita share/icons/hicolor lib/gdk-pixbuf-2.0; do
    if [[ -d "$MINGW_PREFIX/$dir" ]]; then
        mkdir -p "$out/$(dirname "$dir")"
        cp -r "$MINGW_PREFIX/$dir" "$out/$dir"
    fi
done

# Follow imports from the executable and image loaders, including indirect DLLs.
queue=("$out/bin/noctave.exe")
while IFS= read -r -d '' module; do queue+=("$module"); done < <(find "$out" -iname '*.dll' -print0)
for ((i=0; i<${#queue[@]}; i++)); do
    module=${queue[i]}
    if ! objdump -f "$module" | grep -E 'file format pei-x86-64[[:space:]]*$' >/dev/null; then
        echo "Invalid or non-x64 Windows image: $module" >&2
        exit 1
    fi
    imports=$(objdump -p "$module" | awk '/DLL Name:/ {print $3}')
    while read -r dll; do
        if [[ -n "$dll" && -f "$MINGW_PREFIX/bin/$dll" && ! -f "$out/bin/$dll" ]]; then
            cp "$MINGW_PREFIX/bin/$dll" "$out/bin/"
            queue+=("$out/bin/$dll")
        fi
    done <<< "$imports"
done
echo "Portable Windows folder: $out"
if [[ -n ${GITHUB_OUTPUT:-} ]]; then echo "folder=$out" >> "$GITHUB_OUTPUT"; fi
