#!/usr/bin/env bash
set -euo pipefail
tag="v$(awk -F'"' '/^version = /{print $2;exit}' Cargo.toml)"
cd dist
win=Noctave-Setup.exe
if gh release view "$tag" >/dev/null 2>&1; then
    # Never attach a different build to an older version.
    [[ -f $win ]] || exit 0
    git fetch origin "refs/tags/$tag"
    [[ $(git rev-parse 'FETCH_HEAD^{commit}') == "$GITHUB_SHA" ]] || exit 0
    names=$(gh release view "$tag" --json assets --jq '.assets[].name')
    sha256sum "$win" > "$win.sha256"
    grep -Fxq "$win" <<< "$names" && exit 0
    for asset in "$win.sha256" "$win"; do
        if ! grep -Fxq "$asset" <<< "$names"; then
            gh release upload "$tag" "$asset"
        fi
    done
    exit 0
fi
files=(Noctave-amd64.deb Noctave-x86_64.{rpm,AppImage})
if [[ -f $win ]]; then files+=("$win"); fi
sha256sum "${files[@]}" > SHA256SUMS
gh release create "$tag" --target "$GITHUB_SHA" --title "Noctave $tag" \
    --notes "See the [installation guide](https://github.com/$GITHUB_REPOSITORY#install) for requirements and uninstall instructions." \
    "${files[@]}" SHA256SUMS
