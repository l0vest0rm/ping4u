<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/ping4u-logo-dark.svg"><img src="assets/ping4u-logo.svg" alt="Ping4U" width="160"></picture></p>

# Ping4U

[![Rust + GPUI](https://img.shields.io/badge/Desktop-Rust_%2B_GPUI-DEA584?style=flat-square)](#为什么用-ping4u) [![免费使用](https://img.shields.io/badge/Ping4U-免费使用-2EA043?style=flat-square)](https://ping4u.cc/downloads) [![Latest Release](https://img.shields.io/badge/Release-v0.39.5-2563EB?style=flat-square)](https://ping4u.cc/downloads) [![IP 检测](https://img.shields.io/badge/在线体检-IP_纯净度检测-0EA5E9?style=flat-square)](https://ping4u.cc/ip)

**Agent、终端和远程桌面都在你的电脑上运行，电脑、手机都能随时继续工作。**

本地编程 Agent 跑着任务，你不必一直守在工位。离开电脑后，用手机查看进度、追加指令、操作已授权的终端，或在需要时直接查看并控制你的 macOS / Windows 桌面；任务与文件始终留在你自己的电脑上。

Ping4U 把多个编码 Agent、终端会话和按设备授权的远程桌面组织进同一个项目工作区。Agent 与 Shell 运行在你的 **Host 电脑**上，配对后的手机可以发起新任务、继续已有会话，也可以按需接管桌面。内置可选的 **Routing（模型路由与多账号管理）**，用于为受支持的工具配置账号与模型。

[下载客户端](https://ping4u.cc/downloads) · [官网](https://ping4u.cc/) · [快速开始](docs/getting-started.md) · [AI 比价](ai-pricing/README.md) · [羊毛与优惠](deals/README.md) · [IP 检测](ip-check/README.md) · [防封避坑](antiban/README.md) · [English](README.md)

**支持平台：** 桌面 Host 为 macOS / Windows（原生 DMG / ZIP 分发）；移动客户端为 iOS / Android。安装方式与最新版本见[下载页](https://ping4u.cc/downloads)。

**Agent 接入：** Claude Code · Codex · OpenCode · Pi · WorkBuddy · DeepSeek Harness

## 为什么用 Ping4U

- **Rust + GPUI 原生桌面工作空间。** 桌面主界面使用 Rust 编写，编译为原生代码，由 GPUI 渲染；部分管理页面使用系统 WebView。
- **6 种编码 Agent，同一个工作区。** 按项目管理不同工具的会话和终端，直接复用本机官方 CLI / App 的既有配置、登录态与代理环境。
- **手机端续接 Agent、终端与远程桌面。** 配对并授权后，不仅能继续 Agent 对话（支持文档只读预览、异步提问、历史分页与大附件流式导入）和操作终端，还可以直接查看与控制 macOS / Windows 桌面。
- **免费使用，软件与中继均不收费。** 优先走 P2P 端到端加密直连，受限时经加密中继转发，不收取软件或中继费用；模型调用仍使用你自己的供应商账号。

## 看一次实际操作

![Ping4U 桌面 Agent 会话、Routing 配置与手机访问](assets/ping4u-preview.gif)

演示从桌面编程会话开始，经过 Routing 配置，再从手机追加网页修改要求。手机发送下一条指令，Agent 仍在 Host 上执行。

[观看 60 秒完整演示](assets/ping4u-demo.mp4)。GIF 是三个操作片段剪辑而成的 15 秒预览。

## 从一个项目开始

1. **[安装 Ping4U](https://ping4u.cc/downloads)**，打开桌面端并登录。
2. **检查「Agent 管理」。** 选择已经安装、登录，且受当前 Ping4U 版本支持的 Agent。
3. **打开项目，新建会话。** 可以先发送：`解释这个项目的目录结构，先不要修改文件。`
4. **需要命令时打开终端。** 在项目中运行 Shell 命令、查看构建输出或执行测试；执行前先确认当前目录。
5. **离开工位后从手机继续。** 安装 iOS / Android 客户端，在桌面「手机连接」中生成配对码，手机输入后由 Host 确认设备及权限（终端输入、远程桌面均可按设备单独授权）。

Ping4U 登录用于账号认证、设备绑定和中继连接管理。各 Agent 的登录与模型供应商授权仍需分别完成。已有可用的 Agent 配置可直接开始，有账号与模型管理需求时再启用 Routing。[查看完整使用指南 →](docs/getting-started.md)

## 它如何工作

```mermaid
flowchart LR
    Phone["手机客户端（iOS / Android）"] <-->|"WebRTC / DTLS"| Host["Host 服务（macOS / Windows）"]
    subgraph Computer["你的电脑"]
        Desktop["桌面工作空间"] <--> Host
        Host <--> Agents["Agent 会话"]
        Host <--> Terminal["终端 / Shell"]
        Host <--> RemoteDesktop["远程桌面 · 按设备授权"]
        Agents --> Routing["Routing · 可选"]
    end
    Agents -->|"已配置的模型请求"| Provider["模型供应商"]
    Routing --> Provider
```

**执行环境在 Host 上。** 项目目录、Agent 进程和 Shell 都在电脑上。手机发送操作，接收会话内容、终端状态或桌面画面。远程访问时，需要保持 Host 唤醒、服务运行和网络连接。

**Agent 会话与终端是两种工作入口。** 用 Agent 对话推进编程任务，用终端执行 Shell 命令。项目把这些工作组织起来，但不会合并不同 Agent 的对话历史。

**Routing 按需使用。** 它为兼容的工具配置模型接入。模型请求可以直接使用 Agent 已配置的供应商，也可以经过 Routing。应用配置后，仍需用实际请求确认接入成功。

## 接入范围与边界

| 部分 | 实际行为 |
|---|---|
| Agent | 接入 Claude Code、Codex、OpenCode、Pi、WorkBuddy、DeepSeek Harness；复用本机官方配置与登录态，可在「Agent 管理」中检查当前版本支持范围。 |
| 上下文与附件 | 继续原会话保留对话；支持文档只读预览、异步提问、原生历史分页与流式附件导入；新建会话或切换 Agent 各有独立上下文。 |
| 终端 | Shell 在 Host 上运行，使用电脑的文件、工具和环境；手机输入需要 Host 授予对应权限。 |
| 远程桌面 | 支持 macOS / Windows Host 的远程查看与控制，按设备独立授权；不会唤醒休眠中的 Host。 |
| 模型接入 | 使用已配置的供应商，或兼容的 Routing 接入。Agent 登录、供应商额度和模型费用仍分别适用。 |
| 源码 | Ping4U 为闭源应用，本仓库提供公开文档、演示素材、海外 AI 避坑指南与只读诊断脚本。 |

## 海外 AI 工程化工具与避坑指南（ping4u.cc）

除客户端外，我们在 [ping4u.cc](https://ping4u.cc/) 与本仓库同步维护面向海外 AI 用户的 **AI 比价、羊毛优惠、IP 纯净度检测与防封避坑 Runbook**：

| 模块 | 解决什么问题 | 本仓文档与工具 | 官网在线工具 |
|---|---|---|---|
| **AI 订阅与 API 比价** | 对比主流大模型 API 中转站倍率与订阅真实成本，拆解首月新号与手续费套路 | [AI 比价总览](ai-pricing/README.md) | [API 实时比价](https://ping4u.cc/api-transit) |
| **海外 AI 羊毛与优惠** | 汇总 AI 订阅、免费 API 额度、AI 编程工具与云算力限时活动 | [羊毛与优惠总览](deals/README.md) | [实时羊毛 Feed](https://ping4u.cc/deals) |
| **IP 纯净度与泄漏检测** | 排查“IP 检测全绿仍被封”、IPv6 Happy Eyeballs 泄漏与跨国分流问题 | [IP 排查指南](ip-check/README.md) · [本地诊断脚本](scripts/check_ai_network.sh) | [零后端在线 IP 体检](https://ping4u.cc/ip) |
| **防封避坑与报错排查** | 四维风控排查（IP/ASN、TLS、支付 BIN/AVS、行为速率）与 `403`/封号/拒付 SOP | [防封 Runbook](antiban/README.md) · [报错码速查](antiban/error-codes.md) | [每日更新避坑 Wiki](https://ping4u.cc/article) |

> **快速本地 IP / IPv6 分流体检（只读，不修改任何系统配置）**：
> ```bash
> bash scripts/check_ai_network.sh
> ```
> 完整浏览器端 WebRTC / DNS / 多路出口体检请访问：[https://ping4u.cc/ip](https://ping4u.cc/ip)。

## 隐私与安全

手机与 Host 的业务数据通过 WebRTC 传输，使用 DTLS 保护和 Ed25519 签名信令。模型请求是另一条连接：供应商可能收到提示词、相关代码和工具输出。Ping4U 仅包含低频、匿名的启动与基础使用统计，不采集输入内容或本地凭据。

连接元数据、本地凭据存储、统计字段与控制方式，以及传输加密的保护边界，见[隐私与安全说明](docs/privacy-security.md)。

## 常见问题（FAQ）

### 1. Ping4U 会复制或上传我的 Claude Code / Codex 登录凭据吗？
不会。Ping4U 直接复用本机官方 CLI / App 的既有配置、认证、MCP 和代理环境，不创建私有副本，也不复制或上传模型供应商密钥。

### 2. 手机远程控制电脑和执行终端安全吗？
远程连接优先走 WebRTC P2P + DTLS 端到端加密（中继仅转发密文）。手机配对后需在 Host 端人工确认，且终端输入、远程桌面查看/控制权限均可按设备单独开启或随时撤销。

### 3. 使用 Ping4U 收费吗？支持哪些平台？
软件本身及加密中继服务均免费使用；模型调用费用按你自己的供应商账号结算。桌面端支持 macOS / Windows，移动端支持 iOS / Android。

### 4. 如何接入 Agent、排查 IP 泄漏或账号风控？
Agent 配置见[快速开始](docs/getting-started.md)；若遇到地区不支持、降智、`403 TOS_VIOLATION` 或 Stripe 拒付，可先跑 `bash scripts/check_ai_network.sh` 并对照 [IP 检测指南](ip-check/README.md) 与 [高频报错码速查](antiban/error-codes.md)。

## 文档与反馈

- **客户端文档**：[快速开始](docs/getting-started.md) · [隐私与安全](docs/privacy-security.md)
- **海外 AI 避坑与比价**：[AI 比价](ai-pricing/README.md) · [羊毛优惠](deals/README.md) · [IP 检测](ip-check/README.md) · [防封避坑](antiban/README.md) · [支付避坑](antiban/payment-bin-avs.md) · [申诉清单](antiban/appeal-checklist.md)
- **问题反馈**：[Issues](https://github.com/l0vest0rm/ping4u/issues)

想稍后试用或收藏避坑文档，可以 Star 本仓库。报告问题时，请附上 Ping4U 和 Agent 版本、电脑与手机系统、复现步骤、预期结果和实际结果；日志和截图中请移除密钥、配对码与私有内容，不要在公开 Issue 中发布安全漏洞利用细节。
