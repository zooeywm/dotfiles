---
name: niri-computer-use
description: Inspect or operate niri Wayland applications and games through MCP. Strictly forbidden unless the user explicitly says to use computer-use; prefer CLI commands whenever possible.
---

# niri Computer Use

## 使用前提（最高优先级）

- **除非用户明确说了使用 `computer-use`（或 `niri-computer-use`），否则不允许使用**——无论是后台模式还是前台模式，都不得调用任何 `niri-computer-use` / `niri-backgroud` MCP 工具。
- **能通过命令解决的都通过命令解决**：凡是能通过终端命令、CLI、API 或配置文件完成的操作，必须通过命令解决，禁止用 `computer-use` 模拟界面操作替代。

## 选择桌面

- 仅当用户明确要求使用 `computer-use` 且无法通过命令解决时，才默认使用后台模式（`niri-backgroud`）。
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
