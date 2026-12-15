# codex-desktop-git

AUR 的 `codex-desktop-git` 的 `pkgver` 由 Renovate 自动 bump，常滞后于 OpenAI 官方 Linux deb。本目录保留 AUR 的 PKGBUILD，`update.sh` 直接按官方最新 deb 构建安装，不用等 AUR revision。

- `./update.sh`：取官方最新版，构建并安装
- `./update.sh --check`：只输出官方最新版本号（供 `pacman.nu update` 比较）
- `./update.sh --no-install`：只构建，不装

`prepare()` 会调用上游 `install.sh`，从 OpenAI 签名 stable APT 索引解析并下载最新 deb；`pkgver()` 按实际下载到的 deb 版本打戳。deb 缓存在 `~/.cache/codex-desktop/upstream-packages`，同版本重建不会重复下载；构建目录在 `~/.cache/codex-desktop-pkgbuild`。

`pacman.nu` 会识别本目录：`sync` 时对缺失包直接跑 `update.sh`，`update` 时用 `--check` 与已装版本比较并询问是否构建。

注意：本包按 `PACKAGE_WITH_UPDATER=0` 打包，不内置自动更新，升级走本脚本；安装后重启 ChatGPT 桌面端。
