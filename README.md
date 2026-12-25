<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/ping4u-logo-dark.svg"><img src="assets/ping4u-logo.svg" alt="Ping4U" width="148"></picture></p>

# Ping4U

**面向开发者的开源 AI 订阅透明比价、API 中转倍率监测、IP 纯净度体检与报错防封工具箱**（配套跨端多 Agent 本地工作台 **Ping4U Desktop / R2D Code**）。

[![MIT License](https://img.shields.io/badge/Code_License-MIT-2EA043?style=flat-square)](LICENSE) [![Data CC-BY-4.0](https://img.shields.io/badge/Docs_%26_Data-CC--BY--4.0-0EA5E9?style=flat-square)](data/LICENSE) [![T0 Recommended](https://img.shields.io/badge/awesome--ai--relay--and--cards-T0_%232_%7C_中立风控第一_88%2F100-F59E0B?style=flat-square)](https://github.com/waw666waw666/awesome-ai-relay-and-cards) [![API Transit](https://img.shields.io/badge/API_中转监测-43_家公开核验-2563EB?style=flat-square)](https://ping4u.cc/api-transit) [![Rust + GPUI](https://img.shields.io/badge/Desktop-Rust_%2B_GPUI-DEA584?style=flat-square)](#五多-agent-本地工作台ping4u-desktop--r2d-code)

> 🏆 **第三方中立背书**：入选 [awesome-ai-relay-and-cards](https://github.com/waw666waw666/awesome-ai-relay-and-cards) **T0 推荐（#2，中立风控分全榜第一 88/100）**。比价排序与风险评分不受商业赞助干预，不直接售卖、不收款；`/ip` 页底部推广位独立分区并显式标注 `rel="sponsored"`，详见[透明化与隐私自查说明](ip-check/transparency.md)。

[官网 ping4u.cc](https://ping4u.cc/) · [API 中转实时监测](https://ping4u.cc/api-transit) · [全球官方订阅价](https://ping4u.cc/market/official-prices) · [订阅透明比价](https://ping4u.cc/market) · [在线 IP 体检](https://ping4u.cc/ip) · [报错防封速查](https://ping4u.cc/errors) · [下载客户端](https://ping4u.cc/downloads) · [English](README.en.md)

---

## 官网首页总览

[![Ping4U 官网首页：AI 订阅实时行情、官方低价区与含费全包价对比、多路 AI 分流出口与 58 条高频报错速查](assets/screenshot-homepage.png)](https://ping4u.cc/)

<details>
<summary>展开查看子工作台截图：43 家 API 中转倍率与缓存监测 · 深度 IP 纯净度体检</summary>

<br>

**API 中转站倍率、Prompt Cache 命中率与实时测速**（[ping4u.cc/api-transit](https://ping4u.cc/api-transit)）

[![Ping4U API 中转倍率、Prompt Cache 命中与实时延迟监测](assets/screenshot-pricing-workbench.png)](https://ping4u.cc/api-transit)

**深度 IP 纯净度体检 — AI 多路分流出口、WebRTC/DNS 泄露告警与纯净度评分**（[ping4u.cc/ip](https://ping4u.cc/ip)）

[![Ping4U IP 纯净度体检工作台](assets/screenshot-ip-purity-check.png)](https://ping4u.cc/ip)

</details>

---

## 核心实测结论（2026-12 样本）

在挑选海外 AI 订阅、API 中转站或排查开发环境风控前，先看持续巡检里最关键的 3 组实测口径：

- **低价订阅必须按全包价核验**：抽样统计市面上第三方低价 AI 订阅报价中，**38.4%** 绑定“限新号 / 首月半价资格”（老号直接续费会翻车），支付通道手续费平均把实付拉高 **12.2%**，比价必须看含手续费的全包价（All-in Price）。
- **API 中转站倍率差幅最高达 58 倍**：监测的 **43 家**公开核验渠道中，Claude 代表分组倍率横跨 **`0.08×` – `4.70×`**；但低价无状态轮询切号会打穿 **Prompt Cache**，把 Claude Code / Codex 长上下文会话的实际成本放大 **3–5 倍**。
- **跨区官方订阅基准价对比**：覆盖 190+ 国家/地区官网直购、iOS App Store 与 Google Play 原币及人民币/美元实时换算 👉 **[全球官方订阅价对比](https://ping4u.cc/market/official-prices)**。

---

## 一、AI 订阅透明比价（官方跨区基准 + 第三方渠道参考）

选型建议先核对 [190+ 国家/地区官方基准价](https://ping4u.cc/market/official-prices)，再对照第三方渠道的含手续费全包价、老号直充条件与售后周期（第三方报价不代表官方定价；本平台不直接售卖、不收款）。完整在售通道与历史价格走势见 [ping4u.cc/market](https://ping4u.cc/market)：

| 品牌 | 热门订阅档位（样本区间参考） | 本仓详表与避坑 | 官网实时筛选 |
|---|---|---|---|
| **ChatGPT** | Plus 月度 `CNY 4.50–107.00` · Codex 额度 `CNY 90–284` · Pro `$100` 档 `CNY 595–600` · Pro `$200` 档 `CNY 960–1080` | [ChatGPT 订阅详表](deals/brands/chatgpt.md) | [ChatGPT 实时行情](https://ping4u.cc/market/brands/chatgpt) |
| **Claude** | Claude Code 托管 `CNY 35–203` · Pro `CNY 180–475` · Max 5x `CNY 810–836` · Max 20x `CNY 1560` | [Claude 订阅详表](deals/brands/claude.md) | [Claude 实时行情](https://ping4u.cc/market/brands/claude) |
| **Gemini** | AI Pro / Advanced `CNY 25–155` · Ultra `CNY 204–1276` | [Gemini 订阅详表](deals/brands/gemini.md) | [Gemini 实时行情](https://ping4u.cc/market/brands/gemini) |
| **Cursor** | 个人 Pro 席位 vs Teams 团队邀请、月度额度与超额计费核对清单 | [Cursor 选购核对](deals/brands/cursor.md) | [Cursor 实时行情](https://ping4u.cc/market/brands/cursor) |

---

<!-- AUTO-HOME:START -->
## 二、大模型 API 中转站全系列比价（43 家巡检核验快照）

本期共收录 **43 家**公开核验渠道，覆盖对话、代码与生图/视频 10 大系列。查看完整延迟测速与筛选：[ping4u.cc/api-transit](https://ping4u.cc/api-transit) · [全部渠道名录](ai-pricing/providers.md) · [结构化 JSON 快照](data/api-transit-rates-snapshot.json)。

| 模型系列 | 收录渠道数 | 有数值报价 | 代表分组倍率区间 | 官网实时筛选 |
| --- | --- | --- | --- | --- |
| [ChatGPT](ai-pricing/chatgpt.md) | 43 | 43 | `0.02×` – `2.50×` | [实时比价](https://ping4u.cc/api-transit?family=gpt) |
| [Claude](ai-pricing/claude.md) | 39 | 39 | `0.08×` – `4.70×` | [实时比价](https://ping4u.cc/api-transit?family=claude) |
| [Gemini](ai-pricing/gemini.md) | 29 | 29 | `0.10×` – `3.23×` | [实时比价](https://ping4u.cc/api-transit?family=gemini) |
| [DeepSeek](ai-pricing/deepseek.md) | 36 | 36 | `0.06×` – `8.00×` | [实时比价](https://ping4u.cc/api-transit?family=deepseek) |
| [Grok](ai-pricing/grok.md) | 29 | 29 | `0.001×` – `2.50×` | [实时比价](https://ping4u.cc/api-transit?family=grok) |
| [GLM](ai-pricing/glm.md) | 30 | 30 | `0.07×` – `3.47×` | [实时比价](https://ping4u.cc/api-transit?family=glm) |
| [Kimi](ai-pricing/kimi.md) | 27 | 27 | `0.05×` – `3.25×` | [实时比价](https://ping4u.cc/api-transit?family=kimi) |
| [Qwen](ai-pricing/qwen.md) | 15 | 15 | `0.40×` – `5.00×` | [实时比价](https://ping4u.cc/api-transit?family=qwen) |
| [图片生成](ai-pricing/others.md) | 33 | 11 | `0.07×` – `37.50×` | [实时比价](https://ping4u.cc/api-transit?family=image) |
| [视频生成](ai-pricing/others.md) | 17 | 9 | `0.14×` – `236.25×` | [实时比价](https://ping4u.cc/api-transit?family=video) |

> **比价口径**：真实成本 = `官方基准价 × 模型倍率 × 充值汇率`；长上下文代码会话（Claude Code / Codex）务必核对 **Prompt Cache** 命中计费，部分无状态切号低价站缓存命中率极低，实际花销会放大 3–5 倍。详解见 [ai-pricing/README.md](ai-pricing/README.md)。

## 三、海外 AI 羊毛与免费算力优惠（最新抓取 Top 5）

分类直达：[AI 订阅](deals/ai-subscriptions.md) · [大模型 API 赠金](deals/model-api.md) · [AI 编程工具](deals/ai-coding.md) · [云算力](deals/cloud-computing.md) · [VPS](deals/vps.md) · [海外卡与支付](deals/payment.md) · [官网实时流](https://ping4u.cc/deals)

> 说明：以下为公开社区原帖标题，不代表 Ping4U 已核实优惠或有效期。请打开详情确认领取条件。

| 品牌标签 | 原帖标题 | 来源 |
| --- | --- | --- |
| ChatGPT Business、ElevenLabs、AWS、Higgsfield、Notion、Make、Gamma、HubSpot、Google Ads、LinkedIn Ads、OpenAI、Google | 🚨 ChatGPT Business 买一送一又来了！顺手还能申请价值 3588 刀的 ElevenLabs 一年会员，外加 5000 刀 AWS 额度！ | [查看原帖](https://ping4u.cc/deals/x-2134988495110406329) |
| ChatGPT、Google AI Pro、Manus AI、Microsoft 365、Singtel、Canva、MiniMax | 羡慕哭了！新加坡政府直接发钱送 AI 会员了，而且是 ChatGPT Plus、Google AI Pro、Manus 等 5 选 1，免费白嫖整整半年！ | [查看原帖](https://ping4u.cc/deals/x-2134984390375837970) |
| ChatGPT Business、HubSpot | &#36;10 用一年 ChatGPT Business？有网友说跑通了，但跟官网写的不一样。 | [查看原帖](https://ping4u.cc/deals/x-2134982535080010041) |
| ChatGPT Business、ChatGPT、ElevenLabs、AWS、Notion、HubSpot | ChatGPT Business 这次是真买一送一：年付订阅每买 1 个标准席位，就送 1 个免费标准席位，免费席位能用 12 … | [查看原帖](https://ping4u.cc/deals/x-2134958720388112398) |
| ChatGPT、HubSpot | 🚨 10 刀拿下整整一年的 ChatGPT Team 单席位？！原价 300 刀，算下来一个月不到 1 刀！！！ | [查看原帖](https://ping4u.cc/deals/x-2134955432708087948) |
<!-- AUTO-HOME:END -->

---

## 四、配套防封、报错速查与 IP 纯净度体检工具（开源只读）

配置开发环境或使用订阅 / API 中转时，如果遇到 `Region not supported`、`403 TOS_VIOLATION`、`429` 限流降智或终端 CLI 与浏览器出口不一致，直接用这组只读工具排查：

| 工具 / 文档 | 解决什么问题 | 入口 |
|---|---|---|
| **在线浏览器 IP 体检** | 测 WebRTC/DNS 泄漏、住宅 vs 机房属性、Claude/ChatGPT/Grok 多路分流出口与 43 家中转本地 RTT | [ping4u.cc/ip](https://ping4u.cc/ip) · [零日志架构自查](ip-check/transparency.md) |
| **报错码与日志速查库** | 覆盖 ChatGPT / Codex / Claude Code / Gemini / Antigravity / 中转站 58 条高频真实报错，纯前端本地匹配不上传日志 | [在线速查 ping4u.cc/errors](https://ping4u.cc/errors) · [报错矩阵](antiban/error-codes.md) · [JSON 字典](data/ai-ban-error-codes.json) |
| **终端一键只读自检** | 排查代理环境变量、双栈 IPv6 Happy Eyeballs 泄漏与 `/cdn-cgi/trace` 真实落点（不改本机配置） | [Shell 脚本](scripts/check_ai_network.sh) · [Windows/macOS Rust CLI](cli/README.md) |
| **双档分流规则集** | `ai-core`（常驻零误杀）与 `ai-billing-strict`（绑卡按需），同时提供 Clash (`behavior: classical`) 与 Surge 格式 | [ai-core.yaml](rules/ai-core.yaml) · [ai-core.list](rules/ai-core.list) · [规则说明](data/ai-split-tunnel-domains.json) |
| **防封 Runbook & Agent Skill** | Stripe 拒付 / BIN AVS 避坑、申诉清单，以及给 Claude Code / Codex 用的只读网络预检 Skill | [支付避坑](antiban/payment-bin-avs.md) · [申诉清单](antiban/appeal-checklist.md) · [Agent Skill](skills/ping4u-network-preflight/SKILL.md) |

> **快速在终端跑一次只读网络自检**：
> ```bash
> # macOS / Linux（纯只读）
> curl -fsSL https://raw.githubusercontent.com/l0vest0rm/ping4u/main/scripts/check_ai_network.sh | bash
>
> # Windows / macOS / Linux（零依赖 Rust CLI）
> cargo install --git https://github.com/l0vest0rm/ping4u --path cli && ping4u-check
> ```

---

## 五、多 Agent 本地工作台：Ping4U Desktop / R2D Code

除比价监测与防封体检工具箱外，我们也维护免费的跨端多 Agent 本地工作台 **Ping4U Desktop（R2D Code）**（桌面端基于 **Rust + GPUI** 原生渲染，支持配对 iOS / Android 手机通过加密 **WebRTC DTLS + Ed25519 签名信令**远程续接）：

- **在一个工作区管理 6 大本地 Agent**：支持 Claude Code、Codex、OpenCode、Pi、WorkBuddy、DeepSeek Harness，直接复用本机官方 CLI/App 原生配置、登录态、MCP 与代理环境，不创建私有副本。
- **离开电脑也能用手机追问、跑终端或控桌面**：代码文件与进程留在你自己的 macOS / Windows 电脑上，手机终端输入与远程桌面按设备独立授权。
- **软件与加密中继均免费使用**：优先 P2P 直连，模型调用走你自己的供应商账号。

![Ping4U 桌面端多 Agent 会话、Routing 配置与手机远程续接演示](assets/ping4u-preview.gif)

[观看 60 秒完整演示](assets/ping4u-demo.mp4) · [下载客户端](https://ping4u.cc/downloads) · [快速开始](docs/getting-started.md) · [隐私与安全白皮书](docs/privacy-security.md)

---

## 六、常见选型与排障 FAQ

### 1. API 中转站的“模型倍率”和 Prompt Cache 怎么换算真实花销？
不要把标牌 `0.5×` 当成最终价格。真实花销 = `官方单价 × 模型倍率 × (充值汇率 / 7.2)`。重度使用 Claude Code / Codex 跑长上下文时，建议连发两轮相同前缀请求检查 `cache_read_input_tokens` 计费：部分低价无状态号池每轮切上游号导致缓存全 miss，实际账单会比官方还贵。详见 [ai-pricing/README.md](ai-pricing/README.md)。

### 2. 第三方低价订阅和老号续费怎么避坑？
先看是不是“限新号首月资格”或“不保售后的共享 Team 拼车”。主力账号建议优先选支持老号直充或官价低区正规订阅，下单前核对支付通道手续费与售后条款，具体各品牌区间见 [ChatGPT](deals/brands/chatgpt.md) · [Claude](deals/brands/claude.md) · [Gemini](deals/brands/gemini.md) · [Cursor](deals/brands/cursor.md)。

### 3. 为什么 `ip.sb` 全绿，用 Claude / ChatGPT 还是提示地区不支持或被封？
常规查 IP 站只测了单路 IPv4，测不出 IPv6 抢跑直连（Happy Eyeballs）、AI 鉴权/API 子域漏出分流或高共享机房 ASN。跑一遍上面的终端脚本再打开 [ping4u.cc/ip](https://ping4u.cc/ip) 对照，详细排障见 [ip-check/README.md](ip-check/README.md) 与 [antiban/error-codes.md](antiban/error-codes.md)。

### 4. Ping4U 客户端会上传 API Key 吗？收费吗？
不会。Ping4U 直接复用本机官方 CLI / App 配置与登录态，不复制或上传供应商密钥；软件与加密中继均免费使用，详见 [隐私与安全说明](docs/privacy-security.md)。

---

## 社区反馈与许可边界

- **纠错与提报**：[GitHub Discussions](https://github.com/l0vest0rm/ping4u/discussions) · [提报羊毛 / 中转倍率纠错 / Bug](https://github.com/l0vest0rm/ping4u/issues/new/choose)
- **许可与分发边界**：
  - 诊断脚本（`scripts/`）、跨平台 Rust CLI（`cli/`）、Agent Skill（`skills/`）与分流规则（`rules/`）采用 **[MIT License](LICENSE)**；
  - `data/`、`antiban/`、`ip-check/`、`docs/` 原创文档与 Ping4U 自有实测快照采用 **[CC-BY-4.0](data/LICENSE)**（引用请注明 `https://ping4u.cc`）；
  - Ping4U 桌面端与移动端二进制安装包为**闭源免费分发**，不在上述开源授权范围内。
