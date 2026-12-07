# 不走包管理器的工具

Arch 仓库 / AUR 里没有、只能跑官方安装脚本的工具。`pacman.nu sync` 管不到它们，重装机器时按这里手动跑一遍。

## raea

- **是什么**：raea（Render Anything Engine），用 React + TypeScript 写视频、动效、3D 和游戏，在本机 GPU 上用 Rust + Bevy 渲染。命令行是 `raea`，另带一套 agent skill。
- **主页**：<https://raea.io>　**仓库**：<https://github.com/shinyobjectz/raea>（FSL-1.1-ALv2）
- **安装**（2026-12-07 装的是 v0.1.17）：

  ```sh
  curl -fsSL https://raea.io/install | sh
  ```

- **落点**：引擎在 `~/.raea`（约 960 MB），`~/.raea/bin/raea` 软链到 `~/.local/bin/raea`，agent skill 复制到 `~/.claude/skills/raea`。升级就是重跑同一条命令。
- **PATH**：`~/.local/bin` 目前不在 PATH 里，用之前要么 `export PATH="$HOME/.local/bin:$PATH"`，要么写全路径。
- **依赖**：glibc ≥ 2.39、CPU 带 AVX；Linux 上需要 libasound 与 fontconfig（本机已具备，`ldd ~/.raea/bin/raea` 无缺库）。
- **注意**：安装脚本会把 skill 写进 `~/.claude/skills/raea`，那是给 coding agent 看的用法说明，不是系统配置。
