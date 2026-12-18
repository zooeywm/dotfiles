#!/bin/bash
# Launcher for Claude Desktop.
#
# Electron 在 Wayland 合成器下默认跑 X11（XWayland），缩放屏会糊；检测到
# Wayland 会话时显式加 --ozone-platform=wayland。用户自己传的 platform 参数
# 或 $XDG_CONFIG_HOME/claude-desktop-flags.conf 里的参数优先。
set -euo pipefail

flags=()
conf="${XDG_CONFIG_HOME:-${HOME:-}/.config}/claude-desktop-flags.conf"
if [[ -r $conf ]]; then
  while IFS= read -r line || [[ -n $line ]]; do
    line="${line%%#*}"
    [[ -n ${line//[[:space:]]/} ]] || continue
    read -r -a words <<<"$line"
    flags+=("${words[@]}")
  done <"$conf"
fi

platform=()
if [[ -n ${WAYLAND_DISPLAY:-} || ${XDG_SESSION_TYPE:-} == wayland ]]; then
  platform=(--ozone-platform=wayland)
  for f in "${flags[@]}" "$@"; do
    case $f in
      --ozone-platform=* | --ozone-platform-hint=*) platform=() ;;
    esac
  done
fi

exec /usr/lib/claude-desktop/claude-desktop "${platform[@]}" "${flags[@]}" "$@"
