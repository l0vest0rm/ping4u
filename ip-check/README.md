# AI 专用 IP 纯净度检测与网络泄漏排查指南

> 在线零后端浏览器体检：[https://ping4u.cc/ip](https://ping4u.cc/ip) · 深度长文：[IP 纯净度与 DNS/WebRTC 泄漏排查](https://ping4u.cc/article/chatgpt-claude-ip-purity-dns-webrtc-leak-check) · [地区不支持与分流排查](https://ping4u.cc/article/ai-region-not-supported-split-tunneling-ip-guide)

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

## 二、两步完成完整 IP 体检（本地 CLI + 浏览器零后端检测）

### 第 1 步：运行本地只读网络诊断脚本（排查 CLI / 终端与 IPv6 泄漏）

本仓提供无依赖的只读 Shell 脚本，在 macOS / Linux 终端直接运行（不修改任何系统配置，不读取任何账号或密钥）：

```bash
bash scripts/check_ai_network.sh
```

它会依次检查：
1. 当前终端环境是否配置了 `HTTP_PROXY` / `HTTPS_PROXY` / `ALL_PROXY`（很多人浏览器走了代理，但 Claude Code / Codex 终端没走代理）。
2. **IPv4 出口 vs IPv6 出口对比**：直接识别 IPv4 与 IPv6 地区/ASN 不一致的 Happy Eyeballs 泄漏。
3. **关键 AI 端点连通性与握手延迟**：直测 `api.openai.com`、`chatgpt.com`、`claude.ai`、`api.anthropic.com`、`generativelanguage.googleapis.com`。

### 第 2 步：在浏览器做完整零后端 IP 体检

命令行只能反映终端流量，浏览器还涉及 **WebRTC、TLS 指纹、时区/语言一致性与多路并发出口**。直接在你实际使用 AI 的浏览器中打开：

👉 **[https://ping4u.cc/ip](https://ping4u.cc/ip)**

- **纯浏览器端直连**：探测请求由浏览器直接发往目标测试端点，服务端不代理、不留存你的真实拓扑。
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
