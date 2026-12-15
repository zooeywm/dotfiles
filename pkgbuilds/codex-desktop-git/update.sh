#!/usr/bin/env bash
# Build & install the latest ChatGPT desktop (codex-desktop-git) with the
# AUR PKGBUILD checked in next to this script.
#
# 背景：AUR codex-desktop-git 的 pkgver 由 Renovate 自动 bump，常滞后于 OpenAI
# 官方 stable APT 源。PKGBUILD 的 prepare() 会调用上游 install.sh，从签名 APT
# 索引解析并下载最新 deb，pkgver() 再按实际下载到的版本打戳，所以本地直接
# 重建就能拿到最新版，不用等 AUR revision。
#
# 用法：
#   ./update.sh             # 取官方最新版构建并安装
#   ./update.sh --check     # 只输出官方最新版本号（供 pacman.nu update 调用）
#   ./update.sh --no-install
set -euo pipefail
HERE=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
cd "$HERE"

APT_INDEX="https://persistent.oaistatic.com/codex-app-prod/linux/deb/dists/stable/main/binary-amd64/Packages"

latest_version() {
    curl -fsSL --max-time 30 "$APT_INDEX" | awk '/^Version:/ { print $2; exit }'
}

NO_INSTALL=0
for arg in "$@"; do
    case "$arg" in
        --check) latest_version; exit 0 ;;
        --no-install) NO_INSTALL=1 ;;
        -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

latest=$(latest_version)
[[ -n $latest ]] || { echo "无法从官方 APT 索引读取版本号" >&2; exit 1; }
echo "==> 官方最新版本: $latest"

build_dir="${XDG_CACHE_HOME:-$HOME/.cache}/codex-desktop-pkgbuild"
mkdir -p "$build_dir"
export BUILDDIR="$build_dir" PKGDEST="$build_dir"

# deb 缓存在 ~/.cache/codex-desktop/upstream-packages（上游 install.sh 维护），
# 版本没变时重建不会重新下载 ~500MB 的 deb。
args=(--force --syncdeps --noconfirm)
(( NO_INSTALL )) || args+=(--install)
makepkg "${args[@]}"
