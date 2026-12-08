---
name: niri-backgroud
description: Inspect or operate GUI applications and games on the user's independent niri-backgroud desktop. Use for Computer Use on this workstation and for starting or viewing the background desk.
---

# 后台 niri 桌面

只通过名为 `niri-backgroud` 的 MCP 服务控制桌面。首次操作前调用 `status`，确认返回的 `desk` 正是 `niri-backgroud`。服务缺失、连接失败或名称不符时，停止桌面操作。主 niri 不属于这个工作流，即使后台桌面没运行也不能切过去。

- `niri-backgroud start` 启动 1920×1080 的无头桌面，`niri-backgroud status` 检查状态。
- 用户想观看时，用 `niri-backgroud preview` 打开 Wayland GPU 预览。用户可以关窗，或者用 `niri-backgroud close-preview`。这两种方式都让后台任务继续运行。
- `niri-backgroud stop` 会结束整个后台桌面及其中的应用。仅在用户要求停止或重启后台桌面时使用。
- 新环境用 `niri-backgroud register` 把固定连接后台桌面的 MCP 注册到 Codex。其他客户端可将 `~/.local/bin/niri-backgroud serve` 注册为 stdio MCP。上游服务由 dotfiles 的 Cargo 清单管理，预览器由 `pkgbuilds/niri-desk-preview/PKGBUILD` 安装。

需要点击、输入或拖拽时，先读取窗口状态，再获得后台桌面租约，完成后释放。组合拖动使用 MCP 的 `drag`。预览只显示画面，应用操作仍走 MCP。

工具行为和参数见 [上游 0.2.2 Skill](references/upstream.md)。遇到上游文档针对主桌面的示例时，沿用这里的后台范围。
