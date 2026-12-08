---
name: niri-computer-use
description: Inspect or operate niri Wayland applications and games through MCP. Use the independent background desktop by default, or the user's foreground desktop when explicitly requested.
---

# niri Computer Use

## 选择桌面

- 默认使用后台模式。用户只说 Computer Use、测试应用或操作游戏时，目标是 `niri-backgroud`。
- 前台模式仅用于用户在当前任务中明确指定主 niri 桌面的操作。当前任务结束后恢复后台默认。安装本 Skill 本身不授权操作主桌面。
- 每次开始前调用所选连接的 `status` 并确认目标。连接失败或返回的目标不符时停止操作，保持所选模式。

## 后台模式

通过名为 `niri-backgroud` 的 MCP 服务操作，确认 `status.desk` 为 `niri-backgroud`。

- `niri-backgroud start` 启动 1920×1080 的独立无头桌面，`niri-backgroud status` 检查状态。
- 用户想观看时，用 `niri-backgroud preview` 打开 GPU 预览。关窗或执行 `niri-backgroud close-preview` 后，后台任务继续运行。
- `niri-backgroud stop` 会结束后台桌面及其中的应用。仅在用户要求停止或重启后台桌面时使用。
- 新环境用 `niri-backgroud register` 注册 Codex MCP。其他客户端可将 `~/.local/bin/niri-backgroud serve` 注册为 stdio MCP。MCP 程序由 dotfiles 的 Cargo 清单管理，预览器由 `pkgbuilds/niri-desk-preview/PKGBUILD` 安装。

## 前台模式

前台连接名为 `niri-computer-use-foreground`。服务启动命令是 `~/.cargo/bin/niri-computer-use serve`。确认 `status.desk` 为 `null` 或省略，并通过状态和窗口列表核对实际目标。前台输入会作用于用户正在使用的桌面，坐标操作会移动共享鼠标指针。用户切换焦点时，暂停并重新核对目标。

仅在用户要求启用前台连接时注册。Codex 的注册命令如下，其他客户端可用同一个程序和参数注册 stdio MCP。

```sh
codex mcp add niri-computer-use-foreground -- "$HOME/.cargo/bin/niri-computer-use" serve
```

## 操作

先读取窗口状态。点击、输入或拖拽前获得所选桌面的租约，完成后释放。坐标操作使用当前截图引用，连续拖动使用 MCP 的 `drag`。工具行为和参数见 [上游 0.2.2 Skill](references/upstream.md)。使用其示例时沿用本 Skill 已确认的桌面范围。
