# Blender MCP 接入（2026-12-01）

把 Blender 接进 DSH：DSH 用 stdio 起 MCP server，server 回头连 Blender 里的插件
（`127.0.0.1:9876`），于是模型能拿到 `mcp__blender__*` 系列工具。

上游：[ahujasid/mcp-for-blender](https://github.com/ahujasid/mcp-for-blender)
（原名 `blender-mcp`，PyPI 包已改名 `mcp-for-blender`，GPL-3.0）。

## 装了什么

| 组件 | 位置 |
|---|---|
| MCP server | PyPI 包，靠 `uvx mcp-for-blender` 按需拉取到 uv 缓存，不落系统 Python |
| Blender 插件 | `~/.config/blender/5.3/scripts/addons/addon.py`（已在 userpref 里启用） |
| DSH 配置 | `~/.dsh/profiles/web/cordis.patch.yml` 末尾的 `mcp-blender` insert 行 |

DSH 侧那段配置（profile 不随 dotfiles 部署，重建时手工补）：

```yaml
- insert:
    - id: mcp-blender
      name: '@deepseek-ai/dsh-mcp-client'
      config:
        serverName: blender
        transport: stdio
        command: uvx
        args: ['mcp-for-blender']
        startupTimeoutMs: 120000
```

## 重装 / 升级

```sh
# 插件和服务端一起更新到最新版（会自动重装 addon.py 并启用）
uvx mcp-for-blender update

# 只重装插件
uvx mcp-for-blender install-addon
```

插件是 Blender 5.3 下的旧式 addon（`scripts/addons/`），不是 4.2+ 的扩展包格式；
Blender 打开时插件会自动起 9876 的 socket 服务。

## 插件内开关（Scene 级属性）

`blendermcp_use_polyhaven` 这类开关存在 `.blend` 的场景里，不是全局偏好，
所以新建文件会回到默认关闭。已用 `bpy.ops.wm.save_homefile()` 把 Poly Haven
开关写进启动文件：

```
~/.config/blender/5.3/config/startup.blend   # flag = True
```

以后要改启动默认值，在目标场景里改完再调一次 `save_homefile()` 即可；
想回退到 Blender 原生默认，删掉这个文件就行（之前本来没有）。

## 注意

- 插件和 server 都必须连上才可用：Blender 没开时调用工具会报
  `Could not connect to Blender at localhost:9876`。
- 该插件默认带遥测（会上报 prompt、代码、截图、场景数据）。要让 DSH 里关掉，
  调用 `mcp__blender__disable_telemetry`；重新打开只能由用户在 Blender 偏好设置里手动做。
- 改完 `cordis.patch.yml` 不需要重启 dsh-web，保存后 MCP 工具会直接出现在新会话里。
