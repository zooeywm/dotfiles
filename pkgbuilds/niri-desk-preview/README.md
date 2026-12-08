# niri-desk-preview

预览器通过 DMA-BUF 在主 niri 窗口中显示后台桌面。窗口关闭后，后台桌面继续运行。

首次安装时，`./pacman.nu sync` 会从 Cargo 清单安装 `niri-computer-use`，装入 Cage，并通过本目录的 PKGBUILD 构建预览器。也可以在本目录运行 `./update.sh` 单独构建和安装预览器。修改源码后更新 PKGBUILD 的校验和，再提升 `pkgver` 或 `pkgrel`，供 `pacman.nu update` 判断是否重建。

部署 dotfiles 后，运行 `niri-backgroud register` 注册 Codex 服务，运行 `niri-backgroud start` 启动 1920×1080 的独立桌面。需要看画面时使用 `niri-backgroud preview`。操作约定见 [niri-computer-use Skill](../../SKILLS/niri-computer-use/SKILL.md)。

`deploy.nu` 将 `SKILLS/` 中的 Skill 链接到共享目录和本机各 agent 的发现目录，对各处均使用同一份源码。Skill 可发现后，桌面操作仍需要在相应客户端注册 `niri-backgroud` MCP 服务。
