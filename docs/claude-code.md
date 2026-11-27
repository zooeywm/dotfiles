# Claude Code（经 tingyu 中转，模型 deepseek-v4.1-flash）

## 安装

AUR 包，已声明在 `packages/others.toml`：

```bash
paru -S --needed claude-code   # 官方自包含二进制，装到 /opt/claude-code
```

## 配置

配置在 `~/.claude/settings.json`（**600，只在本机，不进仓库**，因为里面有明文 token）。

```json
{
  "env": {
    "ANTHROPIC_BASE_URL": "https://tokens.tingyutech.cn",
    "ANTHROPIC_AUTH_TOKEN": "<来自 ~/.dsh/.credentials.yaml 的 TINGYU_API_KEY>",
    "ANTHROPIC_MODEL": "deepseek-v4.1-flash",
    "ANTHROPIC_SMALL_FAST_MODEL": "deepseek-v4.1-flash",
    "ANTHROPIC_DEFAULT_HAIKU_MODEL": "deepseek-v4.1-flash",
    "ANTHROPIC_DEFAULT_SONNET_MODEL": "deepseek-v4.1-flash",
    "ANTHROPIC_DEFAULT_OPUS_MODEL": "deepseek-v4.1-flash",
    "CLAUDE_CODE_MAX_CONTEXT_TOKENS": "131072",
    "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1"
  }
}
```

要点：

- `ANTHROPIC_BASE_URL` 只写到域名，Claude Code 自己拼 `/v1/messages`；
- tingyu 网关是 new-api，**原生支持 Anthropic Messages 协议**，不需要 claude-code-router / LiteLLM 之类的转换层；
- 认证走 `Authorization: Bearer`，也接受 `x-api-key`，两种都实测 200；
- 各档位（haiku/sonnet/opus/small-fast）都指向同一个 id，避免后台任务去请求不存在的 claude-* 模型；
- `CLAUDE_CODE_MAX_CONTEXT_TOKENS` 是因为 Claude Code 不认识这个 id 时会默认按 1M 估算，设成真实窗口可避免自动压缩时机错位。**deepseek-v4.1-flash 的实际窗口待确认**，目前保守按 128k 设；确认后可改成实际值，或干脆去掉这一行让它按 1M 算。

## 换 key

token 与 DSH 共用同一份凭据：

```bash
key=$(python3 -c "import re;print(re.search(r'TINGYU_API_KEY:\s*(\S+)',open('$HOME/.dsh/.credentials.yaml').read()).group(1))")
python3 - "$key" <<'PY'
import json, sys, pathlib, os
f = pathlib.Path(os.path.expanduser('~/.claude/settings.json'))
d = json.loads(f.read_text()); d['env']['ANTHROPIC_AUTH_TOKEN'] = sys.argv[1]
f.write_text(json.dumps(d, indent=2, ensure_ascii=False) + "\n"); os.chmod(f, 0o600)
PY
```

## 验证

```bash
claude -p "只回复两个字：ok" --output-format text
```

应返回 `ok`。首次交互式启动会走一遍主题/信任目录的引导，属正常。
