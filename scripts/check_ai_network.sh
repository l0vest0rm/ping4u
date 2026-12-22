#!/usr/bin/env bash
# Ping4U Read-Only AI Network & IPv4/IPv6 Split Diagnostic Script
# Usage: curl -fsSL https://ping4u.cc/check.sh | bash
# Source: https://github.com/l0vest0rm/ping4u/blob/main/scripts/check_ai_network.sh
# Strictly read-only: makes no system/proxy changes and reads no credentials.

set -u

if ! command -v curl >/dev/null 2>&1; then
  echo "Error: curl is required to run this diagnostic script." >&2
  exit 1
fi

PROBE_TIMEOUT=5
API_TIMEOUT=6

echo "========================================================================"
echo "  Ping4U Local AI Network Diagnostic (Read-Only)"
echo "  Browser WebRTC / DNS / 43-relay RTT check: https://ping4u.cc/ip"
echo "========================================================================"
echo ""

echo "[1/4] Terminal Proxy Environment Variables"
PROXY_FOUND=0
HAS_HTTP_PROXY=0
HAS_HTTPS_PROXY=0
for var in http_proxy https_proxy all_proxy HTTP_PROXY HTTPS_PROXY ALL_PROXY NO_PROXY no_proxy; do
  val="${!var:-}"
  if [ -n "$val" ]; then
    safe_val="$(printf '%s' "$val" | sed -E 's#(https?|socks5h?)://[^/@]+@#\1://***@#')"
    printf "  %-14s = %s\n" "$var" "$safe_val"
    PROXY_FOUND=1
    case "$var" in
      http_proxy|HTTP_PROXY) HAS_HTTP_PROXY=1 ;;
      https_proxy|HTTPS_PROXY) HAS_HTTPS_PROXY=1 ;;
    esac
  fi
done
if [ "$PROXY_FOUND" -eq 0 ]; then
  echo "  [INFO] No terminal proxy env vars set (normal for Clash/Surge TUN or transparent proxy;"
  echo "         verify actual egress countries in [2/4] and [3/4] below)."
elif [ "$HAS_HTTP_PROXY" -eq 1 ] && [ "$HAS_HTTPS_PROXY" -eq 0 ] && [ -z "${all_proxy:-}${ALL_PROXY:-}" ]; then
  echo "  [WARN] http_proxy is set without https_proxy/all_proxy; HTTPS AI endpoints may bypass proxy."
fi
echo ""

extract_json_ip() {
  printf '%s' "$1" | sed -n 's/.*"ip"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1
}

extract_trace_field() {
  printf '%s\n' "$1" | sed -n "s/^${2}=//p" | head -n 1 | tr -d '\r'
}

echo "[2/4] Dual-Stack Egress Baseline (Zero-Log Reflection Probe)"
V4_RAW="$(curl -4 -fsS --max-time "$PROBE_TIMEOUT" https://ip4.ping4u.cc/.well-known/ip-probe 2>/dev/null || true)"
IPV4="$(extract_json_ip "$V4_RAW")"
if [ -z "$IPV4" ]; then
  IPV4="$(curl -4 -fsS --max-time "$PROBE_TIMEOUT" https://api.ipify.org 2>/dev/null || true)"
fi

V6_RAW="$(curl -6 -fsS --max-time "$PROBE_TIMEOUT" https://ip6.ping4u.cc/.well-known/ip-probe 2>/dev/null || true)"
IPV6="$(extract_json_ip "$V6_RAW")"
if [ -z "$IPV6" ]; then
  IPV6="$(curl -6 -fsS --max-time "$PROBE_TIMEOUT" https://api6.ipify.org 2>/dev/null || true)"
fi

if [ -n "$IPV4" ]; then
  echo "  IPv4 egress : $IPV4"
else
  echo "  IPv4 egress : unavailable / timed out"
fi

if [ -n "$IPV6" ]; then
  echo "  IPv6 egress : $IPV6"
  echo "  [INFO] Both IPv4 and IPv6 are active. Checking target AI domains for IPv6 Happy Eyeballs leaks..."
else
  echo "  IPv6 egress : none (no terminal IPv6 leak)"
fi
echo ""

echo "[3/4] Target AI Domains Real Egress (/cdn-cgi/trace, IPv4 vs IPv6)"
printf "  %-22s %-6s %-6s %-8s %s\n" "Host" "Stack" "Loc" "Colo" "Observed IP"
printf "  %-22s %-6s %-6s %-8s %s\n" "----------------------" "------" "------" "--------" "-------------------------------"

SPLIT_LEAK=0
CROSS_LOC=""
CROSS_MISMATCH=0

for host in claude.ai chatgpt.com grok.com www.anthropic.com; do
  v4_trace="$(curl -4 -fsS --max-time "$PROBE_TIMEOUT" "https://${host}/cdn-cgi/trace" 2>/dev/null || true)"
  v4_ip="$(extract_trace_field "$v4_trace" "ip")"
  v4_loc="$(extract_trace_field "$v4_trace" "loc")"
  v4_colo="$(extract_trace_field "$v4_trace" "colo")"
  if [ -n "$v4_ip" ]; then
    printf "  %-22s %-6s %-6s %-8s %s\n" "$host" "IPv4" "${v4_loc:-?}" "${v4_colo:-?}" "$v4_ip"
    if [ -n "$v4_loc" ]; then
      if [ -z "$CROSS_LOC" ]; then
        CROSS_LOC="$v4_loc"
      elif [ "$CROSS_LOC" != "$v4_loc" ]; then
        CROSS_MISMATCH=1
      fi
    fi
  else
    printf "  %-22s %-6s %-6s %-8s %s\n" "$host" "IPv4" "-" "-" "unreachable / blocked"
  fi

  v6_trace="$(curl -6 -fsS --max-time "$PROBE_TIMEOUT" "https://${host}/cdn-cgi/trace" 2>/dev/null || true)"
  v6_ip="$(extract_trace_field "$v6_trace" "ip")"
  v6_loc="$(extract_trace_field "$v6_trace" "loc")"
  v6_colo="$(extract_trace_field "$v6_trace" "colo")"
  if [ -n "$v6_ip" ]; then
    printf "  %-22s %-6s %-6s %-8s %s\n" "$host" "IPv6" "${v6_loc:-?}" "${v6_colo:-?}" "$v6_ip"
    if [ -n "$v4_loc" ] && [ -n "$v6_loc" ] && [ "$v4_loc" != "$v6_loc" ]; then
      echo "  [WARN] ${host}: IPv4 (${v4_loc}) != IPv6 (${v6_loc}) — Happy Eyeballs IPv6 leak!"
      SPLIT_LEAK=1
    fi
  fi
done

if [ "$SPLIT_LEAK" -eq 1 ]; then
  echo "  [ACTION] Fix IPv6 proxy routing or disable unproxied IPv6 before logging into AI accounts."
fi
if [ "$CROSS_MISMATCH" -eq 1 ]; then
  echo "  [WARN] Target AI domains exited from different countries. Check split-tunnel rules:"
  echo "         https://github.com/l0vest0rm/ping4u/tree/main/rules"
fi
echo ""

echo "[4/4] AI API Endpoint Reachability & TLS Latency"
printf "  %-44s %-8s %-10s\n" "Endpoint" "HTTP" "Total(s)"
printf "  %-44s %-8s %-10s\n" "--------------------------------------------" "------" "--------"

for url in \
  "https://api.anthropic.com" \
  "https://api.openai.com" \
  "https://generativelanguage.googleapis.com"
do
  result="$(curl -sS -o /dev/null --max-time "$API_TIMEOUT" -w "%{http_code} %{time_total}" "$url" 2>/dev/null || echo "ERR -")"
  code="$(printf '%s' "$result" | awk '{print $1}')"
  total="$(printf '%s' "$result" | awk '{print $2}')"
  printf "  %-44s %-8s %-10s\n" "$url" "$code" "$total"
done

echo ""
echo "Notes:"
echo "  - HTTP 401/403/404 on bare API roots is normal for unauthenticated probes;"
echo "    ERR/000 or timeouts indicate routing/TLS blockage."
echo "  - Terminal probes cannot detect browser WebRTC/DNS/fingerprint mismatches."
echo "  - WebRTC / DNS / 43-relay local RTT check -> https://ping4u.cc/ip"
echo "  - Split-tunnel rules & Anti-Ban Runbook   -> https://github.com/l0vest0rm/ping4u"
