---
name: ping4u-network-preflight
description: Read-only preflight check for Claude Code, Codex, and overseas AI CLI network environments. Diagnoses terminal proxy env mismatches, IPv6 Happy Eyeballs leaks, and cross-country split-tunneling before login or after 403/region errors without modifying any user config.
---

# Ping4U AI Network Preflight (Read-Only)

Use this skill when the user encounters `403 TOS_VIOLATION`, `Region not supported`, `Cloudflare 1020`, `account_disabled`, Stripe `card_declined`, or wants to verify their terminal proxy before logging into Claude Code / Codex / Gemini CLI.

## Safety Redlines (Strictly Enforce)

1. **Read-only only**: Never edit `~/.claude`, `~/.codex`, `~/.zshrc`, system proxy settings, or Clash/Surge config files unless the user explicitly asks you to apply a specific change afterwards.
2. **Never read or print secrets**: Never inspect API keys, OAuth tokens, cookies, or credential files. Always redact `user:pass@` inside proxy URLs before echoing.
3. **Never retry failed payments or blocked logins in a loop**: Repeated retries on a dirty node or flagged card increase risk score.

## Diagnostic Procedure

1. **Run the read-only local probe**:
   - If `ping4u-check` is installed, run `ping4u-check`.
   - Otherwise on macOS/Linux, run `bash scripts/check_ai_network.sh` (if inside this repo) or:
     ```bash
     curl -fsSL https://ping4u.cc/check.sh | bash
     ```
2. **Interpret the 4 sections**:
   - **Proxy env vars**: Empty vars are normal when using Clash/Surge TUN mode (`[INFO]`); check actual exit countries in step 3.
   - **Dual-stack baseline (`ip4/ip6.ping4u.cc/.well-known/ip-probe`)**: Note whether both IPv4 and IPv6 are active.
   - **Target AI `/cdn-cgi/trace` (`claude.ai`, `chatgpt.com`, `grok.com`, `www.anthropic.com`)**:
     - If IPv4 `loc=` and IPv6 `loc=` differ on the same host → **IPv6 Happy Eyeballs leak**. Advise routing IPv6 through the same proxy or disabling unproxied IPv6 on that interface.
     - If `claude.ai` and `chatgpt.com` exit in different countries → **split-tunnel mismatch**. Point the user to `rules/ai-core.yaml` (`behavior: classical`) or `rules/ai-core.list`.
   - **API TLS latency**: HTTP `401/403/404` on bare roots means TLS succeeded; `000`/timeout means routing blockage.
3. **Cross-reference error codes**:
   - Match the user's exact error string against `data/ai-ban-error-codes.json` or `antiban/error-codes.md` and report the concrete first stop-loss step.
4. **Browser follow-up**:
   - Remind the user that terminal checks cannot inspect browser WebRTC, DNS leaks, or fingerprint mismatches; direct them to open `https://ping4u.cc/ip` in the same browser used for AI web logins.
