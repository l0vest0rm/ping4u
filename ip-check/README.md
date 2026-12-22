# AI 专用 IP 纯净度检测与网络泄漏排查指南

> 在线浏览器直连体检：[https://ping4u.cc/ip](https://ping4u.cc/ip) · [透明化架构与零日志探针自查](transparency.md) · 深度长文：[IP 纯净度与 DNS/WebRTC 泄漏排查](https://ping4u.cc/article/chatgpt-claude-ip-purity-dns-webrtc-leak-check) · [地区不支持与分流排查](https://ping4u.cc/article/ai-region-not-supported-split-tunneling-ip-guide)

很多用户用常规“IP 欺诈分查询网站”测出来全绿，但打开 **Claude、Claude Code、ChatGPT 或 Gemini** 依然遇到 **地区不支持（Region not supported）、频繁人机验证、明显降智甚至秒封**。核心原因在于：常规检测站只测了你访问那个网站时的单个 IPv4 出口，而没有还原 AI 厂商实际看到的完整网络画像。

---

## 一、为什么“常规 IP 检测全绿”还是被封？4 个最常见盲区

| 盲区 | 实际发生了什么 | 典型症状 | 排查方式 |
|---|---|---|---|
| **1. IPv6 Happy Eyeballs 泄漏** | 你的代理只接管了 IPv4 流量，系统/浏览器优先通过本地或机房 IPv6 直连了 AI 服务端 | 测 IPv4 全绿，但 Claude / OpenAI 判定地区异常或直接 403 | 运行 `bash scripts/check_ai_network.sh`，对比 IPv4 与 IPv6 出口是否分裂 |
| **2. 规则分流不一致（跨国出口）** | `chatgpt.com`、`auth.openai.com`、`api.openai.com`、`claude.ai`、Stripe 支付域名被分流到了不同国家节点 | 登录页正常、付款失败；或网页版正常、CLI（Claude Code / Codex）报错 | 检查代理分流规则组，确保同一厂商的登录、业务、API 与支付域名走同一出口 |
| **3. DNS / WebRTC 暴露真实位置** | 代理走了美国节点，但本地 DNS 解析或浏览器 WebRTC 暴露了非支持地区 IP | 反复弹 Cloudflare 验证、ChatGPT 降智或提示地区不可用 | 使用 [ping4u.cc/ip](https://ping4u.cc/ip) 在浏览器端直连检测 DNS 与 WebRTC |
| **4. 高危 ASN / 多人共享脏出口** | 廉价机场节点被成百上千人同时用于注册、自动化脚本或高频并发，ASN 信誉极差 | 新号秒封 `account_disabled`、老号触发 `403 TOS_VIOLATION` | 避免使用高频公共机场节点登录/绑卡，优先固定、低共享度出口 |

---

## 二、两步完成完整 IP 体检（本地 CLI + 浏览器直连检测）

### 第 1 步：运行本地只读网络诊断（排查 CLI / 终端与 IPv6 泄漏）

macOS / Linux 终端一行命令直接运行（只读，不改系统配置，不读任何账号或密钥）：

```bash
curl -fsSL https://ping4u.cc/check.sh | bash
```

Windows 用户可使用本仓开源的跨平台 Rust CLI [cli/ping4u-check](../cli/src/main.rs)：

```bash
cargo install --git https://github.com/l0vest0rm/ping4u --path cli
ping4u-check
```

它会依次检查：
1. 当前终端代理环境变量（脱敏打印；开启 TUN 虚拟网卡时为空属正常，不误报）。
2. **双栈零日志基线**：直打 `ip4.ping4u.cc/.well-known/ip-probe` 与 `ip6.ping4u.cc/.well-known/ip-probe` 确认终端 IPv4/IPv6 活跃状态。
3. **目标 AI 域名真实双栈出口国别**：用 `-4` / `-6` 直测 `claude.ai`、`chatgpt.com`、`grok.com`、`www.anthropic.com` 的 `/cdn-cgi/trace`，直接抓出 IPv6 Happy Eyeballs 抢跑与分流漏域。
4. **API 端点 TLS 连通与耗时**：直测 `api.anthropic.com`、`api.openai.com`、`generativelanguage.googleapis.com`。

### 第 2 步：在浏览器做完整多路出口与 WebRTC 体检

命令行只能反映终端流量，浏览器还涉及 **WebRTC、TLS 指纹、时区/语言一致性与多路并发出口**。直接在你实际使用 AI 的浏览器中打开：

👉 **[https://ping4u.cc/ip](https://ping4u.cc/ip)**

- **浏览器直连 + 零日志反射探针**：目标站点探测由浏览器直连完成；`ip4/ip6.ping4u.cc` 反射探针配置 `access_log off` 零日志落盘；详情与 Chrome DevTools 自查步骤见 [透明化架构与隐私自查说明](transparency.md)。
- **重点核对 4 项**：
  1. IPv4 / IPv6 出口国家是否完全一致（若代理不支持干净的 IPv6，建议在代理侧统一接管或禁用未分流的 IPv6 出口）；
  2. 浏览器时区、系统语言与出口地区的合理性；
  3. WebRTC 是否泄漏非代理公网地址；
  4. 访问 OpenAI / Anthropic / Google / Cloudflare 目标端点是否存在异常拦截或高延迟抖动。

---

## 三、常见网络与代理配置避坑原则

1. **登录、绑卡、日常使用尽量固定同一地区节点**：短时间内在美/日/新/欧之间频繁切换，是触发风控的头号诱因。
2. **明确区分“浏览器代理”和“终端 CLI 代理”**：使用 Claude Code、Codex、OpenCode 时，确认终端代理与浏览器登录态走同一出口；详见 [CLI 与代理工具配置 Wiki](https://ping4u.cc/article/wiki-07-tools-cli-proxy)。
3. **不要在已触发风控的节点上连续注册/登录多个账号**：单节点短时间多账号操作极易导致关联封禁。

---

## 延伸阅读

- [Wiki 01：网络与 IP 环境完整规范](https://ping4u.cc/article/wiki-01-network-env)
- [Wiki 07：CLI 工具与代理分流避坑](https://ping4u.cc/article/wiki-07-tools-cli-proxy)
- [防封避坑总览 Runbook](../antiban/README.md) · [高频报错码速查](../antiban/error-codes.md)
