# claude-desktop

Anthropic 只发布 Debian/Ubuntu 的官方 APT 源（`downloads.claude.ai/claude-desktop/apt`），Arch 没有官方包。本目录直接下载官方 deb，按 Arch 打包习惯重新打包，不使用 AUR 的版本。

- `./update.sh`：取官方最新版，构建并安装
- `./update.sh --check`：只输出官方最新版本号（供 `pacman.nu update` 比较）
- `./update.sh --no-install`：只构建，不装

`PKGBUILD` 的 `pkgver`/`sha256sums` 与官方 stable APT 索引一致；`update.sh` 会先比对版本，不一致时提示更新 PKGBUILD。deb 缓存在 `~/.cache/claude-desktop-pkgbuild/src`，同版本重建不会重复下载；构建产物在 `~/.cache/claude-desktop-pkgbuild`。

启动器 `/usr/bin/claude-desktop`（`claude-desktop.sh`）在 Wayland 会话下自动加 `--ozone-platform=wayland`，并读取 `~/.config/claude-desktop-flags.conf` 里的额外参数。

第三方推理网关配置见 `~/.config/Claude/claude_desktop_config.json` 的 `deploymentMode: "3p"` 与托管配置（`inferenceProvider: "gateway"`、`inferenceGatewayBaseUrl`、`inferenceGatewayApiKey` 等）。
