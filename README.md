<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/ping4u-logo-dark.svg"><img src="assets/ping4u-logo.svg" alt="Ping4U" width="160"></picture></p>

# Ping4U

[![Rust + GPUI](https://img.shields.io/badge/Desktop-Rust_%2B_GPUI-DEA584?style=flat-square)](#why-ping4u) [![Free to use](https://img.shields.io/badge/Ping4U-Free_to_use-2EA043?style=flat-square)](https://ping4u.cc/downloads) [![Latest Release](https://img.shields.io/badge/Release-v0.39.5-2563EB?style=flat-square)](https://ping4u.cc/downloads) [![IP Check](https://img.shields.io/badge/Online_Tool-IP_Purity_Check-0EA5E9?style=flat-square)](https://ping4u.cc/ip)

**Run coding agents, terminals, and remote desktop on your computer. Keep working from your desk or your phone.**

When a local coding agent is working through a task, you can step away from your desk. Use your phone to check progress, send a follow-up, run a command in an authorized terminal, or view and control your macOS / Windows desktop when needed. Your files and processes stay on your own computer.

Ping4U brings coding agents, terminal sessions, and per-device authorized remote desktop into a shared project workspace. Agents and shells run on your **host machine**. Pair a phone to start new tasks, resume existing sessions, or take over the desktop on demand. Enable **Routing** if you want to manage multiple accounts and configure model access for supported tools.

[Download](https://ping4u.cc/downloads) · [Website](https://ping4u.cc/) · [Getting started](docs/getting-started.md) · [AI Pricing](ai-pricing/README.md) · [Deals](deals/README.md) · [IP Check](ip-check/README.md) · [Anti-Ban Guide](antiban/README.md) · [中文](README.zh-CN.md)

**Platforms:** macOS and Windows hosts (native DMG / ZIP packages); iOS and Android clients. See [Downloads](https://ping4u.cc/downloads) for installation options and available releases.

**Agent integrations:** Claude Code · Codex · OpenCode · Pi · WorkBuddy · DeepSeek Harness

## Why Ping4U

- **A Rust + GPUI native desktop workspace.** The main desktop interface is written in Rust, compiled to native code, and rendered with GPUI. Some management pages use the system WebView.
- **Six coding agents in one workspace.** Organize conversations and terminals by project while reusing your existing local official CLI/App configurations, sign-in state, MCP servers, and proxy settings.
- **Continue agents, terminals, and remote desktop from your phone.** Pair and authorize a phone to resume agent sessions (with read-only document preview, async prompts, history pagination, and streaming attachments), operate terminals, or view and control your macOS / Windows desktop.
- **Free to use, with no software or relay fees.** Prefers encrypted WebRTC P2P direct connections and falls back to an encrypted relay at no cost. Model requests still use your own provider accounts.

## See it in action

![Desktop agent sessions, Routing setup, and phone access in Ping4U](assets/ping4u-preview.gif)

The demo starts with a coding session on the desktop, shows how to configure Routing, and ends with a follow-up from the phone asking the agent to adjust a web page. The phone sends the instruction; the agent carries it out on the host.

[Watch the full 60-second demo](assets/ping4u-demo.mp4). The GIF shows three excerpts in 15 seconds.

## Start with one project

1. **[Install Ping4U](https://ping4u.cc/downloads).** Open the desktop app and sign in.
2. **Check Agent Management.** Choose an agent that is installed, signed in, and supported by your version of Ping4U.
3. **Open a project and start a session.** Try: `Explain this project's directory structure. Do not change any files.`
4. **Open a terminal when you need a shell.** Run commands, inspect build output, or run tests. Check the working directory before running commands.
5. **Continue from your phone when you need to.** Install the iOS / Android app, generate a pairing code under **Phone Connection** on the desktop, enter it on the phone, and approve the device and per-device permissions (terminal input, remote desktop) on the host.

Signing in authenticates your Ping4U account, binds devices to it, and manages relay connections. Sign in to each agent and authorize model providers separately. If your agent is already configured, you can start right away and enable Routing only when needed. [Read the full setup guide →](docs/getting-started.md)

## How it works

```mermaid
flowchart LR
    Phone["Phone client (iOS / Android)"] <-->|"WebRTC / DTLS"| Host["Host service (macOS / Windows)"]
    subgraph Computer["Your computer"]
        Desktop["Desktop workspace"] <--> Host
        Host <--> Agents["Agent sessions"]
        Host <--> Terminal["Terminal / shell"]
        Host <--> RemoteDesktop["Remote desktop · per-device auth"]
        Agents --> Routing["Routing · optional"]
    end
    Agents -->|"Model requests using the agent's configuration"| Provider["Model provider"]
    Routing --> Provider
```

**Tasks run on the host.** Your project files, agent processes, and shells stay on your computer. The phone sends input and receives conversation content, terminal output, or desktop frames. For remote access, keep the host awake and online, with the host service running.

**Agent conversations and terminals are separate.** Use a conversation for coding tasks and a terminal for shell commands. A project groups both kinds of work. Ping4U does not merge conversation histories across agents.

**Routing is optional.** It configures model access for compatible tools. Agents can send model requests to their configured provider directly or through Routing. After applying a configuration, send a model request to verify that it works.

## Integrations and limits

| Area | What to expect |
|---|---|
| Agents | Integrations include Claude Code, Codex, OpenCode, Pi, WorkBuddy, and DeepSeek Harness. Reuses your native local setup; check Agent Management for version support. |
| Context & attachments | Resume an existing session to keep context; supports read-only document preview, async prompts, native history pagination, and streaming attachments. |
| Terminal | The shell runs on the host and uses its files, tools, and environment. Entering commands from a phone requires permission from the host. |
| Remote desktop | Supports macOS and Windows desktop viewing and control with per-device authorization. Does not wake a sleeping host. |
| Model access | Use the agent's configured provider or a compatible Routing connection. Agent sign-in requirements, provider limits, and model charges still apply. |
| Source | Ping4U is distributed as a closed-source application. This repository contains public documentation, demo media, AI troubleshooting guides, and a read-only network diagnostic script. |

## AI Pricing, Deals, IP Check & Anti-Ban Guides (ping4u.cc)

Alongside the client, we maintain structured guides and read-only network diagnostics right in this repository, backed by live tools on [ping4u.cc](https://ping4u.cc/):

| Module | What it covers | Repo Docs & Tools | Live Web Tool |
|---|---|---|---|
| **AI Pricing & API Transit** | Compare LLM API relay multipliers and real subscription costs without new-user bait pricing | [AI Pricing Overview](ai-pricing/README.md) | [Live API Pricing](https://ping4u.cc/api-transit) |
| **AI Deals & Free Credits** | Curated feed for AI subscriptions, free API credits, dev tools, and cloud offers | [Deals Overview](deals/README.md) | [Deals Feed](https://ping4u.cc/deals) |
| **IP Purity & Leak Check** | Diagnose IPv6 Happy Eyeballs leaks, ASN/egress mismatches, and region blocks | [IP Check Guide](ip-check/README.md) · [Local Script](scripts/check_ai_network.sh) | [Zero-Backend IP Check](https://ping4u.cc/ip) |
| **Anti-Ban & Error Runbook** | 4-dimension risk diagnostics (IP/ASN, TLS, BIN/AVS, rate) and error-code SOPs (`403`, bans, appeals) | [Anti-Ban Runbook](antiban/README.md) · [Error Codes](antiban/error-codes.md) | [Daily Wiki & Articles](https://ping4u.cc/article) |

> **Quick read-only local IP / IPv6 split check:**
> ```bash
> bash scripts/check_ai_network.sh
> ```
> For full browser-side WebRTC / DNS / multi-egress diagnostics, visit [https://ping4u.cc/ip](https://ping4u.cc/ip).

## Privacy and security

Application data between the phone and host travels over WebRTC with DTLS encryption and Ed25519 signed signaling. Model requests use a separate connection: providers may receive prompts, relevant code, and tool output. Ping4U collects only low-volume, anonymous startup and usage analytics, and never captures input content or local credentials.

See [Privacy & security](docs/privacy-security.md) for details on connection metadata, local credential storage, analytics fields and controls, and what transport encryption covers.

## FAQ

### 1. Does Ping4U copy or upload my Claude Code / Codex credentials?
No. Ping4U directly reuses your locally installed official CLI/App home, authentication, MCP servers, and proxy environment. It never creates shadow copies or uploads provider API keys.

### 2. Is mobile remote desktop and terminal access secure?
Connections prefer encrypted WebRTC P2P + DTLS (relays only forward encrypted payloads). Every paired phone must be approved on the host, and terminal input / remote desktop permissions can be granted or revoked per device.

### 3. Is Ping4U free, and which platforms are supported?
Both the Ping4U apps and relay service are free; model usage is billed directly by your own providers. Desktop hosts support macOS and Windows; mobile clients support iOS and Android.

## Docs and feedback

- **Client docs:** [Getting started](docs/getting-started.md) · [Privacy & security](docs/privacy-security.md)
- **Overseas AI guides (zh-CN):** [AI Pricing](ai-pricing/README.md) · [Deals](deals/README.md) · [IP Check](ip-check/README.md) · [Anti-Ban Runbook](antiban/README.md) · [Error Codes](antiban/error-codes.md)
- **Feedback:** [Issues](https://github.com/l0vest0rm/ping4u/issues)

Star this repository to find it again when you're ready to try Ping4U. When reporting a bug, include your Ping4U and agent versions, host and phone operating systems, steps to reproduce, and what you expected versus what happened. Remove credentials, pairing codes, and private content from logs and screenshots. Do not publish vulnerability exploit details in public issues.
