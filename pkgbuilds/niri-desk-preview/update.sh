#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

if [[ ${1:-} == --check ]]; then
    makepkg --printsrcinfo | awk '$1 == "pkgver" { version = $3 } $1 == "pkgrel" { release = $3 } END { print version "-" release }'
    exit
fi

build_dir="${XDG_CACHE_HOME:-$HOME/.cache}/niri-desk-preview"
mkdir -p "$build_dir"
export BUILDDIR="$build_dir" PKGDEST="$build_dir"
exec makepkg --syncdeps --install --needed
