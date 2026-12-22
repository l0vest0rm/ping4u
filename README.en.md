<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/ping4u-logo-dark.svg"><img src="assets/ping4u-logo.svg" alt="Ping4U" width="148"></picture></p>

# Ping4U — AI API Pricing, Anti-Ban Network Diagnostics & Rust + GPUI Multi-Agent Workspace

[![MIT License](https://img.shields.io/badge/Code_License-MIT-2EA043?style=flat-square)](LICENSE) [![Data CC-BY-4.0](https://img.shields.io/badge/Docs_%26_Data-CC--BY--4.0-0EA5E9?style=flat-square)](data/LICENSE) [![Rust + GPUI](https://img.shields.io/badge/Desktop-Rust_%2B_GPUI-DEA584?style=flat-square)](#ping4u-desktop-rust--gpui-multi-agent-workspace) [![Online IP Check](https://img.shields.io/badge/Online_Tool-IP_Purity_Check-2563EB?style=flat-square)](https://ping4u.cc/ip)

[Website](https://ping4u.cc/) · [Live API Transit Pricing](https://ping4u.cc/api-transit) · [Browser IP Check](https://ping4u.cc/ip) · [Deals Feed](https://ping4u.cc/deals) · [Downloads](https://ping4u.cc/downloads) · [中文主页](README.md)

> **Neutrality & disclosure:** Pricing rankings and IP/risk evaluations are not influenced by paid placements. Third-party affiliate links at the bottom of `/ip` are visually separated, tagged `rel="sponsored"`, and independent of check results. See [Transparency & Self-Audit](ip-check/transparency.md).

---

## Key Observed Findings (2026-12 Sample)

- **Hidden subscription conditions:** Across sampled third-party discount AI subscription listings, **38.4%** carry new-account or first-month-only restrictions, and payment gateway fees raise actual all-in cost by **12.2%** on average.
- **API relay multiplier dispersion & Prompt Cache impact:** Across **43** monitored public API relays, representative Claude multipliers span **`0.08×` to `4.70×`**. Stateless upstream account rotation breaks **Prompt Cache**, inflating real long-context coding session costs by **3–5×**.
- **Why "green IP score" still gets blocked:** Single-IPv4 lookup sites miss **IPv6 Happy Eyeballs leaks**, split-tunnel mismatches between web/CLI/billing domains, and high-abuse shared datacenter ASNs.

---

## Read-Only Local Network & IPv6 Leak Diagnostics

### One-line Shell Check (macOS / Linux)

```bash
curl -fsSL https://ping4u.cc/check.sh | bash
```

Verify byte-for-byte parity between `ping4u.cc/check.sh` and this repo before running:

```bash
diff -u <(curl -fsSL https://ping4u.cc/check.sh) \
  <(curl -fsSL https://raw.githubusercontent.com/l0vest0rm/ping4u/main/scripts/check_ai_network.sh)
```

### Cross-Platform Rust CLI (Windows / macOS / Linux)

```bash
cargo install --git https://github.com/l0vest0rm/ping4u --path cli
ping4u-check --json
```

### Split-Tunnel Rulesets & Agent Preflight Skill

- **Two-tier split-tunnel rules** generated from [data/ai-split-tunnel-domains.json](data/ai-split-tunnel-domains.json):
  - Always-on core AI domains (zero collateral interception of normal Stripe/Cloudflare/X traffic): [rules/ai-core.list](rules/ai-core.list) · [rules/ai-core.yaml](rules/ai-core.yaml) (use `behavior: classical` in Clash).
  - On-demand billing & verification tier (enable only while adding cards or appealing): [rules/ai-billing-strict.list](rules/ai-billing-strict.list) · [rules/ai-billing-strict.yaml](rules/ai-billing-strict.yaml).
- **Structured error-code dictionary:** [data/ai-ban-error-codes.json](data/ai-ban-error-codes.json) · [antiban/error-codes.md](antiban/error-codes.md).
- **Coding-agent preflight skill:** [skills/ping4u-network-preflight/SKILL.md](skills/ping4u-network-preflight/SKILL.md).

For browser-side WebRTC, DNS, and multi-egress checks (backed by zero-log `ip4/ip6.ping4u.cc` Nginx reflection probes with `access_log off`), visit **[https://ping4u.cc/ip](https://ping4u.cc/ip)**.

---

## Ping4U Desktop (Rust + GPUI Multi-Agent Workspace)

Run coding agents, terminals, and per-device authorized remote desktop on your macOS or Windows computer, and continue sessions from your iOS / Android phone over encrypted WebRTC DTLS + Ed25519 signed signaling.

- **Native Rust + GPUI desktop UI** with 6 agent integrations: Claude Code, Codex, OpenCode, Pi, WorkBuddy, and DeepSeek Harness.
- **Reuses your native local CLI/App setup** (home, auth, MCP servers, proxy environment) without copying or uploading provider credentials.
- **Free to use** with no software or relay fees.

![Desktop agent sessions, Routing setup, and phone access in Ping4U](assets/ping4u-preview.gif)

[Watch 60s full demo](assets/ping4u-demo.mp4) · [Download](https://ping4u.cc/downloads) · [Getting Started](docs/getting-started.md) · [Privacy & Security](docs/privacy-security.md)

---

## License & Distribution Boundaries

- Scripts (`scripts/`), cross-platform Rust CLI (`cli/`), agent skill (`skills/`), and split-tunnel rules (`rules/`): **[MIT License](LICENSE)**.
- Original troubleshooting guides and Ping4U first-party datasets (`data/`, `antiban/`, `ip-check/`, `docs/`): **[CC-BY-4.0](data/LICENSE)** (please attribute `https://ping4u.cc`).
- Ping4U desktop and mobile application binaries are distributed free of charge as **closed-source software** and are outside the open-source licenses above.
