# `ping4u-check` — 跨平台只读 AI 网络防封诊断工具（Rust）

零外部依赖的纯标准库 Rust CLI，适用于 **Windows (PowerShell / CMD)、macOS 与 Linux**（依赖系统自带的 `curl` / `curl.exe`）：

- 严格只读：不修改任何系统/代理配置，不读取任何账号或 API Key，代理 URL 中的认证字段自动脱敏；
- 检查终端代理环境变量（支持 TUN 虚拟网卡模式不误报）；
- 探测 `ip4.ping4u.cc/.well-known/ip-probe` 与 `ip6.ping4u.cc/.well-known/ip-probe` 零日志双栈基线；
- 用 `-4` / `-6` 直测 `claude.ai`、`chatgpt.com`、`grok.com`、`www.anthropic.com` 的 `/cdn-cgi/trace`，自动抓出 Happy Eyeballs IPv6 泄漏与跨国分流冲突；
- 支持 `--json` 结构化输出，便于脚本或 Agent 消费。

## 安装与使用

```bash
cargo install --git https://github.com/l0vest0rm/ping4u --path cli

# 人类可读报告
ping4u-check

# 结构化 JSON 输出
ping4u-check --json
```
