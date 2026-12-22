<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/ping4u-logo-dark.svg"><img src="assets/ping4u-logo.svg" alt="Ping4U" width="148"></picture></p>

# Ping4U — 海外 AI 订阅/API 中转比价、IP 防封体检与 Rust 多 Agent 工作台

[![MIT License](https://img.shields.io/badge/Code_License-MIT-2EA043?style=flat-square)](LICENSE) [![Data CC-BY-4.0](https://img.shields.io/badge/Docs_%26_Data-CC--BY--4.0-0EA5E9?style=flat-square)](data/LICENSE) [![Rust + GPUI](https://img.shields.io/badge/Desktop-Rust_%2B_GPUI-DEA584?style=flat-square)](#ping4u-desktoprust--gpui-多-agent-本地工作台) [![Online IP Check](https://img.shields.io/badge/Online_Tool-IP_Purity_Check-2563EB?style=flat-square)](https://ping4u.cc/ip)

[官网 ping4u.cc](https://ping4u.cc/) · [API 实时比价](https://ping4u.cc/api-transit) · [在线 IP 体检](https://ping4u.cc/ip) · [羊毛情报](https://ping4u.cc/deals) · [下载客户端](https://ping4u.cc/downloads) · [English](README.en.md)

> **中立口径说明**：本站比价排序与环境风险评分不受商业赞助干预；官网 `/ip` 页面底部的第三方推广链接均独立分区、显式标注 `rel="sponsored"`，与检测结果完全无关。详见[透明化架构与隐私自查说明](ip-check/transparency.md)。

---

## 核心观测结论（Quick Answer · 2026-12 实测样本）

如果你在挑海外 AI 订阅、API 中转站，或者查“为什么 `ip.sb` 全绿照样被 Claude / ChatGPT 封号”，直接看我们巡检和实测里最容易踩坑的 4 组数字：

- **低价代充/第三方订阅的隐藏门槛**：抽样统计市面上低价 AI 订阅报价中，**38.4%** 绑定“限新号 / 首月半价资格”，直接续费老号会翻车；支付通道手续费平均把实付拉高 **12.2%**，比价必须算全包价（All-in Price）。
- **API 中转站不能只盯标牌倍率**：监测的 **43 家**公开核验中转站里，Claude 代表分组倍率跨度从 **`0.08×` 到 `4.70×`**（58 倍差幅）。真实单价 = `官方基准价 × 模型倍率 × 充值汇率`，更致命的是部分无状态轮询切号通道会打穿 **Prompt Cache**，把 Claude Code / Codex 长会话的真实花销放大 **3–5 倍**。
- **“IP 全绿仍被封”的头号原因不是 IPv4 脏**：常见查 IP 站只测单路 IPv4，而 `claude.ai` / `chatgpt.com` / `api.openai.com` 在双栈环境下会触发 **Happy Eyeballs IPv6 抢跑直连**，或者网页、终端 CLI、Stripe 支付域名被分流到了不同国家节点。
- **跨区官方订阅价查询**：190+ 国家/地区原币与汇率对比请直接在官网查看 [全球官方订阅价对比](https://ping4u.cc/market/official-prices)（本仓库仅开源 Ping4U 自有采集核验数据与原创排障工具）。

---

## 实时数据快照（自动同步）

<!-- AUTO-HOME:START -->
### 1. 主流大模型 API 中转站倍率区间（巡检核验快照）

本期共收录 **43 家**公开核验渠道，完整榜单与本地并发测速请访问 [ping4u.cc/api-transit](https://ping4u.cc/api-transit) · [结构化 JSON 快照](data/api-transit-rates-snapshot.json)。

| 模型系列 | 收录渠道数 | 有数值报价 | 代表分组倍率区间 | 官网实时筛选 |
| --- | --- | --- | --- | --- |
| [ChatGPT](ai-pricing/chatgpt.md) | 43 | 43 | `0.02×` – `2.50×` | [实时比价](https://ping4u.cc/api-transit?family=gpt) |
| [Claude](ai-pricing/claude.md) | 39 | 39 | `0.08×` – `4.70×` | [实时比价](https://ping4u.cc/api-transit?family=claude) |
| [Gemini](ai-pricing/gemini.md) | 29 | 29 | `0.10×` – `3.23×` | [实时比价](https://ping4u.cc/api-transit?family=gemini) |
| [DeepSeek](ai-pricing/deepseek.md) | 36 | 36 | `0.06×` – `8.00×` | [实时比价](https://ping4u.cc/api-transit?family=deepseek) |
| [Grok](ai-pricing/grok.md) | 29 | 29 | `0.001×` – `2.50×` | [实时比价](https://ping4u.cc/api-transit?family=grok) |
| [GLM](ai-pricing/glm.md) | 30 | 30 | `0.07×` – `3.47×` | [实时比价](https://ping4u.cc/api-transit?family=glm) |

### 2. 最新抓取 AI 算力与订阅优惠线索（Top 5）

> 说明：以下为公开社区原帖标题，不代表 Ping4U 已核实优惠或有效期。请打开详情确认领取条件。 全部线索见 [deals/README.md](deals/README.md) · [ping4u.cc/deals](https://ping4u.cc/deals)。

| 品牌标签 | 原帖标题 | 来源 |
| --- | --- | --- |
| ChatGPT Business、ElevenLabs、AWS、Higgsfield、Notion、Make、Gamma、HubSpot、Google Ads、LinkedIn Ads、OpenAI、Google | 🚨 ChatGPT Business 买一送一又来了！顺手还能申请价值 3588 刀的 ElevenLabs 一年会员，外加 5000 刀 AWS 额度！ | [查看原帖](https://ping4u.cc/deals/x-2134988495110406329) |
| ChatGPT、Google AI Pro、Manus AI、Microsoft 365、Singtel、Canva、MiniMax | 羡慕哭了！新加坡政府直接发钱送 AI 会员了，而且是 ChatGPT Plus、Google AI Pro、Manus 等 5 选 1，免费白嫖整整半年！ | [查看原帖](https://ping4u.cc/deals/x-2134984390375837970) |
| ChatGPT Business、HubSpot | &#36;10 用一年 ChatGPT Business？有网友说跑通了，但跟官网写的不一样。 | [查看原帖](https://ping4u.cc/deals/x-2134982535080010041) |
| ChatGPT Business、ChatGPT、ElevenLabs、AWS、Notion、HubSpot | ChatGPT Business 这次是真买一送一：年付订阅每买 1 个标准席位，就送 1 个免费标准席位，免费席位能用 12 … | [查看原帖](https://ping4u.cc/deals/x-2134958720388112398) |
| ChatGPT、HubSpot | 🚨 10 刀拿下整整一年的 ChatGPT Team 单席位？！原价 300 刀，算下来一个月不到 1 刀！！！ | [查看原帖](https://ping4u.cc/deals/x-2134955432708087948) |
<!-- AUTO-HOME:END -->

---

## 终端一键网络防封体检（只读 · 不改本机配置）

### 方式 A：macOS / Linux 一行命令直跑

```bash
curl -fsSL https://ping4u.cc/check.sh | bash
```

不放心 `curl | bash`？执行前先用一行命令比对官网脚本与本仓 [scripts/check_ai_network.sh](scripts/check_ai_network.sh) 是否逐字节一致：

```bash
diff -u <(curl -fsSL https://ping4u.cc/check.sh) \
  <(curl -fsSL https://raw.githubusercontent.com/l0vest0rm/ping4u/main/scripts/check_ai_network.sh)
```

脚本只做只读检查，不读 API Key、不改代理配置，跑完约 5–10 秒，依次查 4 件事：
1. 终端代理环境变量（自动把 `user:pass@` 脱敏成 `***@`；使用 TUN 虚拟网卡时为空属正常，不误报）；
2. `ip4.ping4u.cc/.well-known/ip-probe` 与 `ip6.ping4u.cc/.well-known/ip-probe` 零日志双栈出口基线；
3. 直接用 `-4` / `-6` 探测 `claude.ai`、`chatgpt.com`、`grok.com`、`www.anthropic.com` 的 `/cdn-cgi/trace`，对比真实落点国别（`loc=`）和边缘机房（`colo=`），一眼抓出 IPv6 抢跑或分流漏域；
4. `api.anthropic.com`、`api.openai.com`、`generativelanguage.googleapis.com` 的 TLS 握手连通与耗时。

> 终端只能反映命令行流量，浏览器端 WebRTC 泄漏、DNS 出口与 43 家中转站并发测速请打开：[https://ping4u.cc/ip](https://ping4u.cc/ip)（[架构与零日志 Nginx 配置自查](ip-check/transparency.md)）。

### 方式 B：Windows / macOS / Linux 跨平台 Rust CLI

Windows PowerShell 没有 `bash` 时，可以直接用本仓开源的轻量只读 Rust 工具 [cli/ping4u-check](cli/src/main.rs)（支持 `--json` 输出）：

```bash
cargo install --git https://github.com/l0vest0rm/ping4u --path cli
ping4u-check
```

### 方式 C：给 Claude Code / Codex 用的防封自检 Skill

把 [skills/ping4u-network-preflight/SKILL.md](skills/ping4u-network-preflight/SKILL.md) 放进项目的 `.claude/skills/` 或 `.agents/skills/`，在登录报错、换节点或遇到 `403` 前直接让 Agent 跑只读网络预检（不修改你的 `~/.claude` / `~/.codex` 配置）。

---

## 防封分流规则集（双档隔离 · 防误杀日常流量）

很多现成 AI 规则把 `stripe.com`、`challenges.cloudflare.com` 甚至泛 `google.com` 塞进默认分流，导致平时逛普通海外网站全被强行拐进 AI 住宅节点。本仓从单一 JSON 真相源 [data/ai-split-tunnel-domains.json](data/ai-split-tunnel-domains.json) 拆分生成两档规则：

| 档位 | 适用场景 | 包含范围 | Surge / Shadowrocket / Loon / Mihomo (`.list`) | Clash / Clash Verge (`.yaml`) |
|---|---|---|---|---|
| **`ai-core`（日常常驻）** | 长期开启，零误杀普通网站 | Anthropic / OpenAI（含 LiveKit 语音与 Sora）/ Gemini（含地区校验与 NotebookLM）/ Grok（`grok.com`, `x.ai`，不含 `x.com`）/ Cursor | [rules/ai-core.list](rules/ai-core.list) | [rules/ai-core.yaml](rules/ai-core.yaml) |
| **`ai-billing-strict`（按需开启）** | 仅绑卡、续费、封号申诉时临时开启 | Stripe 支付域、Arkose / FunCaptcha、`challenges.cloudflare.com` | [rules/ai-billing-strict.list](rules/ai-billing-strict.list) | [rules/ai-billing-strict.yaml](rules/ai-billing-strict.yaml) |

> **Clash / Clash Verge 订阅注意**：规则条目带 `DOMAIN-SUFFIX,` 前缀，配置 `rule-providers` 时**必须显式指定 `behavior: classical`**（写 `behavior: domain` 会整份静默失效）：
> ```yaml
> rule-providers:
>   ping4u-ai-core:
>     type: http
>     behavior: classical
>     url: "https://raw.githubusercontent.com/l0vest0rm/ping4u/main/rules/ai-core.yaml"
>     path: ./ruleset/ping4u-ai-core.yaml
>     interval: 86400
> ```

---

## 高频封号报错码速查（Top 8）

遇到报错**切忌在同一个脏节点或同一张卡上连点重试**——连续失败本身会叠加风控权重。结构化字典见 [data/ai-ban-error-codes.json](data/ai-ban-error-codes.json)，完整排障见 [antiban/error-codes.md](antiban/error-codes.md)。

| 报错原文 / 症状 | 常见平台 | 高概率根因 | 第一时间怎么止损 |
|---|---|---|---|
| `403 TOS_VIOLATION` / `Your account has been disabled` | Claude / Claude Code | 脏出口、IPv6 泄漏、跨国跳节点或多人共享 | 立刻停止在同节点登其他号，留存账单并对照[申诉清单](antiban/appeal-checklist.md) |
| `account_disabled` / `account_deactivated` | OpenAI / ChatGPT | 黑卡/批量代充、低价 Team 拼车连坐 | 核查最近 7 天是否换过代充或拼车席位 |
| `Region not supported` / `Cloudflare 1020` | 全平台 | IPv6 走本地直连、认证/API 域名漏出分流 | 跑 `curl -fsSL https://ping4u.cc/check.sh \| bash` + [ping4u.cc/ip](https://ping4u.cc/ip) 抓双栈分裂 |
| `Stripe card_declined` / `do_not_honor` | Claude / OpenAI / Cursor | 卡段（BIN）风控、AVS 账单地址与 IP 国家不一致 | **立刻停刷 24 小时**，核对 BIN 与节点地区，见[支付避坑](antiban/payment-bin-avs.md) |
| `phone_suspended` / 收不到验证码 | Claude / OpenAI | 廉价接码号段拉黑或号码归属地与 IP 冲突 | 停止连发验证码，排查号码来源 |
| 明显降智 / PoW 校验极慢 / 频繁限流 | ChatGPT | 高共享机房 IP 静默降级或浏览器指纹异常 | 用 [ping4u.cc/ip](https://ping4u.cc/ip) 测出口属性与 WebRTC/DNS |
| 扣款成功但套餐未生效（`Plus missing`） | ChatGPT / Claude | 苹果/Google 内购回执延迟，或 Google 登录与邮箱密码登录进错号 | 核对邮箱登录方式与扣款回执，别重复扣款 |
| Claude Code 登录回调失败 / 额度异常 | Claude Code | 终端代理与浏览器出口不一致，或 OAuth 回调被拦截 | 对齐终端与浏览器出口，见[IP 排查指南](ip-check/README.md) |

---

## Ping4U Desktop（Rust + GPUI 多 Agent 本地工作台）

除了上面的比价与防封工具，我们也开发了免费的跨端多 Agent 工作台 **Ping4U Desktop**（桌面端基于 **Rust + GPUI** 原生渲染，配对 iOS / Android 手机端通过 **WebRTC DTLS + Ed25519 签名信令**远程续接）：

- **在一个项目工作区同时跑 6 个本地编程 Agent**：支持 Claude Code、Codex、OpenCode、Pi、WorkBuddy、DeepSeek Harness，直接复用你本机官方 CLI/App 的既有配置、登录态、MCP 与代理环境，不创建私有影子副本。
- **离开工位用手机继续看进度、发追问、操作终端或远程桌面**：代码文件与进程始终留在你自己的 macOS / Windows 电脑上；手机端按设备独立授权终端输入与远程桌面权限，随时撤销。
- **免费使用，不收软件费和中继费**：优先加密 WebRTC P2P 直连，直连失败自动走免费加密中继（模型费用仍走你自己的账号）。

![Ping4U 桌面端多 Agent 会话、Routing 配置与手机远程续接演示](assets/ping4u-preview.gif)

[观看 60 秒完整演示](assets/ping4u-demo.mp4) · [下载 macOS / Windows / iOS / Android 客户端](https://ping4u.cc/downloads) · [客户端快速开始](docs/getting-started.md) · [隐私与安全白皮书](docs/privacy-security.md)

---

## 高频排障 FAQ

### 1. 为什么 `ip.sb` 或欺诈分网站全绿，打开 Claude / ChatGPT 还是提示地区不支持或被封？
因为常规查 IP 站只测了你访问它时的单路 IPv4。常见踩坑有三种：① 系统开了双栈，浏览器或 CLI 通过本地 IPv6 绕过代理直连了 `claude.ai`（Happy Eyeballs）；② 代理分流遗漏了 `auth.openai.com`、`chatgpt.livekit.cloud` 或 Gemini 的 `*-pa.googleapis.com` 校验域；③ 节点本身是多人高频共享的机房 ASN。跑一遍 `curl -fsSL https://ping4u.cc/check.sh | bash` 和 [ping4u.cc/ip](https://ping4u.cc/ip) 通常 1 分钟就能定位。

### 2. API 中转站的“模型倍率”和 Prompt Cache 命中率怎么换算真实成本？
不要把标牌 `0.5×` 当成最终价格。真实成本 = `官方单价 × 模型倍率 × (充值人民币汇率 / 7.2)`。如果你重度用 Claude Code / Codex 跑长上下文，还要实测连续两轮相同前缀请求的 `cache_read_input_tokens` 扣费：某些靠无状态号池轮询的低价站每轮换上游号，Prompt Cache 命中率接近 0，账单会直接膨胀 3–5 倍。各渠道倍率与实测入口见 [ai-pricing/README.md](ai-pricing/README.md)。

### 3. 终端里的 Claude Code / Codex 和浏览器代理出口不一致怎么排查？
浏览器通常走系统代理或插件，而终端子进程默认只认 `HTTPS_PROXY` / `ALL_PROXY` 或全局 TUN 虚拟网卡。运行 `ping4u-check` 或 `curl -fsSL https://ping4u.cc/check.sh | bash`，把第 `[3/4]` 步输出的 `claude.ai` / `chatgpt.com` 出口 IP 与浏览器打开 [ping4u.cc/ip](https://ping4u.cc/ip) 看到的出口 IP 比对一下，不一致就在代理客户端开启 TUN 模式或统一终端环境变量。

### 4. Ping4U 客户端会上传我的模型 API Key 或登录态吗？软件收费吗？
不会。Ping4U 直接复用本机官方 CLI / App 的原生目录与登录态，不复制或上传供应商密钥；手机与主机间走 WebRTC DTLS 加密传输，仅包含低频匿名启动/基础使用统计（详见[隐私与安全说明](docs/privacy-security.md)）。软件与加密中继均免费使用。

---

## 仓库目录与许可边界

- **目录索引**：[ai-pricing/](ai-pricing/README.md)（API 比价）· [deals/](deals/README.md)（优惠线索）· [antiban/](antiban/README.md)（防封与报错 SOP）· [ip-check/](ip-check/README.md)（IP 排查与透明化审计）· [rules/](rules/ai-core.list)（双档分流规则）· [data/](data/ai-ban-error-codes.json)（结构化 JSON）· [cli/](cli/src/main.rs)（Rust 跨平台诊断工具）· [skills/](skills/ping4u-network-preflight/SKILL.md)（Agent 预检技能）
- **社区反馈**：[GitHub Discussions](https://github.com/l0vest0rm/ping4u/discussions) · [提交线索/纠错/Bug](https://github.com/l0vest0rm/ping4u/issues/new/choose)
- **许可与分发边界**：
  - 仓库内诊断脚本（`scripts/`）、跨平台 Rust CLI（`cli/`）、Agent 技能（`skills/`）与分流规则代码（`rules/`）采用根目录 **[MIT License](LICENSE)**；
  - `data/`、`antiban/`、`ip-check/` 与 `docs/` 下的 Ping4U 原创排障文档、报错字典与自有实测快照采用 **[CC-BY-4.0](data/LICENSE)**（引用请注明来源 `https://ping4u.cc`）；
  - Ping4U 桌面端与移动端二进制安装包为**闭源免费分发**，不在上述开源授权范围内。
