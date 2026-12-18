#!/usr/bin/env bash
# Build & install the latest Claude Desktop from Anthropic's official APT repo
# with the PKGBUILD checked in next to this script.
#
# 背景：Anthropic 只发 Debian/Ubuntu 的官方 APT 源，没有 Arch 官方包，也不
# 用 AUR 的打包；PKGBUILD 直接下载官方 deb 重新打包。版本号从官方 stable
# APT 的 Packages 索引读取，不依赖 AUR。
#
# 用法：
#   ./update.sh             # 取官方最新版构建并安装
#   ./update.sh --check     # 只输出官方最新版本号（供 pacman.nu update 调用）
#   ./update.sh --no-install
set -euo pipefail
HERE=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cd "$HERE"

APT_INDEX="https://downloads.claude.ai/claude-desktop/apt/stable/dists/stable/main/binary-amd64/Packages"

latest_version() {
    curl -fsSL --max-time 30 "$APT_INDEX" |
        awk '/^Version:/ { print $2 }' |
        sort -V | tail -n 1
}

NO_INSTALL=0
for arg in "$@"; do
    case "$arg" in
        --check) latest_version; exit 0 ;;
        --no-install) NO_INSTALL=1 ;;
        -h|--help) sed -n '2,14p' "$0"; exit 0 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

latest=$(latest_version)
[[ -n $latest ]] || { echo "无法从官方 APT 索引读取版本号" >&2; exit 1; }
echo "==> 官方最新版本: $latest"

# PKGBUILD 里写死的 pkgver 只在官方发布新版时需要同步；这里自动比对，
# 不一致就提示改 PKGBUILD 的 pkgver/sha256sums（避免版本号悄悄错配）。
cur=$(sed -n 's/^pkgver=//p' PKGBUILD)
if [[ $cur != "$latest" ]]; then
    echo "!! PKGBUILD pkgver=$cur 落后于官方最新版 $latest，请更新 PKGBUILD 的 pkgver 与 sha256sums" >&2
    exit 1
fi

build_dir="${XDG_CACHE_HOME:-$HOME/.cache}/claude-desktop-pkgbuild"
mkdir -p "$build_dir/src"
export BUILDDIR="$build_dir" PKGDEST="$build_dir" SRCDEST="$build_dir/src"

args=(--force --syncdeps --noconfirm)
(( NO_INSTALL )) || args+=(--install)
makepkg "${args[@]}"
