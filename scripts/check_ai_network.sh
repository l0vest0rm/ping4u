#!/usr/bin/env bash
# Ping4U Read-Only AI Network & IPv4/IPv6 Split Diagnostic Script
# Usage: bash scripts/check_ai_network.sh
# Strictly read-only: makes no system/proxy changes and reads no credentials.

set -u

if ! command -v curl >/dev/null 2>&1; then
  echo "Error: curl is required to run this diagnostic script." >&2
  exit 1
fi

TIMEOUT=8

echo "================================================================"
echo "  Ping4U Local AI Network Diagnostic (Read-Only)"
echo "  Full browser-side IP/WebRTC/DNS check: https://ping4u.cc/ip"
echo "================================================================"
echo ""

echo "[1/3] Terminal Proxy Environment Variables"
PROXY_FOUND=0
for var in http_proxy https_proxy all_proxy HTTP_PROXY HTTPS_PROXY ALL_PROXY NO_PROXY no_proxy; do
  val="${!var:-}"
  if [ -n "$val" ]; then
    # Redact embedded user:pass@ credentials if present in proxy URL
    safe_val="$(printf '%s' "$val" | sed -E 's#(https?|socks5h?)://[^/@]+@#\1://***@#')"
    printf "  %-14s = %s\n" "$var" "$safe_val"
    PROXY_FOUND=1
  fi
done
if [ "$PROXY_FOUND" -eq 0 ]; then
  echo "  (none set — terminal tools rely on TUN/system proxy or direct routing)"
fi
echo ""

echo "[2/3] IPv4 vs IPv6 Egress Check (Happy Eyeballs Leak Detection)"
IPV4="$(curl -4 -fsS --max-time "$TIMEOUT" https://api.ipify.org 2>/dev/null || true)"
IPV6="$(curl -6 -fsS --max-time "$TIMEOUT" https://api6.ipify.org 2>/dev/null || true)"

if [ -n "$IPV4" ]; then
  echo "  IPv4 egress : $IPV4"
  IPV4_META="$(curl -4 -fsS --max-time "$TIMEOUT" "https://ipinfo.io/${IPV4}/json" 2>/dev/null || true)"
  if [ -n "$IPV4_META" ]; then
    V4_COUNTRY="$(printf '%s' "$IPV4_META" | sed -n 's/.*"country"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
    V4_ORG="$(printf '%s' "$IPV4_META" | sed -n 's/.*"org"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
    [ -n "$V4_COUNTRY" ] && echo "  IPv4 info   : country=${V4_COUNTRY} org=${V4_ORG:-unknown}"
  fi
else
  echo "  IPv4 egress : unavailable / timed out"
fi

if [ -n "$IPV6" ]; then
  echo "  IPv6 egress : $IPV6"
  IPV6_META="$(curl -6 -fsS --max-time "$TIMEOUT" "https://ipinfo.io/${IPV6}/json" 2>/dev/null || true)"
  if [ -n "$IPV6_META" ]; then
    V6_COUNTRY="$(printf '%s' "$IPV6_META" | sed -n 's/.*"country"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
    V6_ORG="$(printf '%s' "$IPV6_META" | sed -n 's/.*"org"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
    [ -n "$V6_COUNTRY" ] && echo "  IPv6 info   : country=${V6_COUNTRY} org=${V6_ORG:-unknown}"
  fi
else
  echo "  IPv6 egress : none (no IPv6 leak on terminal egress)"
fi

if [ -n "${V4_COUNTRY:-}" ] && [ -n "${V6_COUNTRY:-}" ] && [ "$V4_COUNTRY" != "$V6_COUNTRY" ]; then
  echo "  [WARN] IPv4 (${V4_COUNTRY}) and IPv6 (${V6_COUNTRY}) countries differ!"
  echo "         Apps using Happy Eyeballs may leak traffic via IPv6 and trigger AI region/ban checks."
elif [ -n "$IPV4" ] && [ -n "$IPV6" ]; then
  echo "  [INFO] Both IPv4 and IPv6 are active. Verify both exit via the same proxy/ASN."
fi
echo ""

echo "[3/3] AI Endpoint Reachability & TLS Latency"
printf "  %-44s %-8s %-10s\n" "Endpoint" "HTTP" "Total(s)"
printf "  %-44s %-8s %-10s\n" "--------------------------------------------" "------" "--------"

ENDPOINTS=(
  "https://api.openai.com/"
  "https://chatgpt.com/"
  "https://claude.ai/"
  "https://api.anthropic.com/"
  "https://generativelanguage.googleapis.com/"
)

for url in "${ENDPOINTS[@]}"; do
  result="$(curl -sS -o /dev/null --max-time "$TIMEOUT" -w "%{http_code} %{time_total}" "$url" 2>/dev/null || echo "ERR -")"
  code="$(printf '%s' "$result" | awk '{print $1}')"
  total="$(printf '%s' "$result" | awk '{print $2}')"
  printf "  %-44s %-8s %-10s\n" "$url" "$code" "$total"
done

echo ""
echo "Notes:"
echo "  - HTTP 401/403/404 on bare API roots (e.g. api.openai.com, api.anthropic.com) is normal"
echo "    for unauthenticated probes; ERR/000 or timeouts indicate routing/TLS blockage."
echo "  - Terminal probes cannot detect browser WebRTC/DNS/fingerprint mismatches."
echo "  - Run the zero-backend browser check at: https://ping4u.cc/ip"
echo "  - Troubleshooting Runbook: https://ping4u.cc/article"
