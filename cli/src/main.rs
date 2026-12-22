use std::env;
use std::io;
use std::process::{Command, ExitCode};

const PROBE_TIMEOUT_SECS: &str = "5";
const API_TIMEOUT_SECS: &str = "6";

const PROXY_ENV_KEYS: [&str; 8] = [
    "http_proxy",
    "https_proxy",
    "all_proxy",
    "HTTP_PROXY",
    "HTTPS_PROXY",
    "ALL_PROXY",
    "NO_PROXY",
    "no_proxy",
];

const TRACE_HOSTS: [&str; 4] = ["claude.ai", "chatgpt.com", "grok.com", "www.anthropic.com"];

const API_ENDPOINTS: [&str; 3] = [
    "https://api.anthropic.com",
    "https://api.openai.com",
    "https://generativelanguage.googleapis.com",
];

#[derive(Debug, Clone, PartialEq, Eq)]
struct ProxyVar {
    key: String,
    value_redacted: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct TraceSample {
    ip: String,
    loc: String,
    colo: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct HostTraceReport {
    host: String,
    ipv4: Option<TraceSample>,
    ipv6: Option<TraceSample>,
    ipv6_leak: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct EndpointReport {
    url: String,
    http_code: String,
    total_secs: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct DiagnosticReport {
    proxy_vars: Vec<ProxyVar>,
    asymmetric_http_proxy: bool,
    baseline_ipv4: Option<String>,
    baseline_ipv6: Option<String>,
    hosts: Vec<HostTraceReport>,
    split_leak_detected: bool,
    cross_host_country_mismatch: bool,
    endpoints: Vec<EndpointReport>,
}

fn curl_bin() -> &'static str {
    if cfg!(windows) {
        "curl.exe"
    } else {
        "curl"
    }
}

fn run_curl(args: &[&str]) -> io::Result<String> {
    let output = Command::new(curl_bin()).args(args).output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "curl exited with status {}",
            output.status
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn fetch_text(stack: Option<&str>, url: &str, timeout: &str) -> Option<String> {
    let mut args: Vec<&str> = Vec::with_capacity(6);
    if let Some(flag) = stack {
        args.push(flag);
    }
    args.push("-fsS");
    args.push("--max-time");
    args.push(timeout);
    args.push(url);
    run_curl(&args).ok()
}

fn probe_endpoint_latency(url: &str) -> EndpointReport {
    let args = [
        "-sS",
        "-o",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
        "--max-time",
        API_TIMEOUT_SECS,
        "-w",
        "%{http_code} %{time_total}",
        url,
    ];
    match run_curl(&args) {
        Ok(out) => {
            let mut parts = out.split_whitespace();
            let http_code = parts.next().unwrap_or("ERR").to_string();
            let total_secs = parts.next().unwrap_or("-").to_string();
            EndpointReport {
                url: url.to_string(),
                http_code,
                total_secs,
            }
        }
        Err(_) => EndpointReport {
            url: url.to_string(),
            http_code: "ERR".to_string(),
            total_secs: "-".to_string(),
        },
    }
}

/// Redacts embedded credentials (`scheme://user:pass@host`) inside proxy URLs.
fn redact_proxy_url(raw: &str) -> String {
    let Some(scheme_pos) = raw.find("://") else {
        return raw.to_string();
    };
    let after_scheme = scheme_pos + 3;
    let rest = &raw[after_scheme..];
    let authority_end = rest.find('/').unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    let Some(at_pos) = authority.rfind('@') else {
        return raw.to_string();
    };
    format!("{}***@{}", &raw[..after_scheme], &rest[at_pos + 1..])
}

/// Extracts `"ip":"..."` from the reflection probe JSON without external crates.
fn parse_json_ip(body: &str) -> Option<String> {
    let key_idx = body.find("\"ip\"")?;
    let after_key = &body[key_idx + 4..];
    let colon_idx = after_key.find(':')?;
    let after_colon = after_key[colon_idx + 1..].trim_start();
    let quoted = after_colon.strip_prefix('"')?;
    let end_quote = quoted.find('"')?;
    let ip = quoted[..end_quote].trim();
    if ip.is_empty() {
        None
    } else {
        Some(ip.to_string())
    }
}

/// Parses Cloudflare `/cdn-cgi/trace` `key=value` lines.
fn parse_trace(body: &str) -> Option<TraceSample> {
    let mut ip = String::new();
    let mut loc = String::new();
    let mut colo = String::new();
    for line in body.lines() {
        let trimmed = line.trim_end_matches('\r');
        if let Some(v) = trimmed.strip_prefix("ip=") {
            ip = v.trim().to_string();
        } else if let Some(v) = trimmed.strip_prefix("loc=") {
            loc = v.trim().to_string();
        } else if let Some(v) = trimmed.strip_prefix("colo=") {
            colo = v.trim().to_string();
        }
    }
    if ip.is_empty() {
        None
    } else {
        Some(TraceSample { ip, loc, colo })
    }
}

fn collect_proxy_env() -> (Vec<ProxyVar>, bool) {
    let mut vars = Vec::new();
    let mut has_http = false;
    let mut has_https = false;
    let mut has_all = false;
    for key in PROXY_ENV_KEYS {
        if let Ok(val) = env::var(key) {
            if !val.is_empty() {
                match key {
                    "http_proxy" | "HTTP_PROXY" => has_http = true,
                    "https_proxy" | "HTTPS_PROXY" => has_https = true,
                    "all_proxy" | "ALL_PROXY" => has_all = true,
                    _ => {}
                }
                vars.push(ProxyVar {
                    key: key.to_string(),
                    value_redacted: redact_proxy_url(&val),
                });
            }
        }
    }
    (vars, has_http && !has_https && !has_all)
}

fn probe_baseline(stack: &str, primary_url: &str, fallback_url: &str) -> Option<String> {
    if let Some(raw) = fetch_text(Some(stack), primary_url, PROBE_TIMEOUT_SECS) {
        if let Some(ip) = parse_json_ip(&raw) {
            return Some(ip);
        }
    }
    fetch_text(Some(stack), fallback_url, PROBE_TIMEOUT_SECS)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn evaluate_hosts(
    hosts: Vec<(&str, Option<TraceSample>, Option<TraceSample>)>,
) -> (Vec<HostTraceReport>, bool, bool) {
    let mut reports = Vec::with_capacity(hosts.len());
    let mut split_leak = false;
    let mut first_v4_loc: Option<String> = None;
    let mut cross_mismatch = false;

    for (host, ipv4, ipv6) in hosts {
        let leak = match (&ipv4, &ipv6) {
            (Some(v4), Some(v6)) => !v4.loc.is_empty() && !v6.loc.is_empty() && v4.loc != v6.loc,
            _ => false,
        };
        if leak {
            split_leak = true;
        }
        if let Some(v4) = &ipv4 {
            if !v4.loc.is_empty() {
                match &first_v4_loc {
                    None => first_v4_loc = Some(v4.loc.clone()),
                    Some(prev) if prev != &v4.loc => cross_mismatch = true,
                    _ => {}
                }
            }
        }
        reports.push(HostTraceReport {
            host: host.to_string(),
            ipv4,
            ipv6,
            ipv6_leak: leak,
        });
    }
    (reports, split_leak, cross_mismatch)
}

fn run_diagnostics() -> DiagnosticReport {
    let (proxy_vars, asymmetric_http_proxy) = collect_proxy_env();
    let baseline_ipv4 = probe_baseline(
        "-4",
        "https://ip4.ping4u.cc/.well-known/ip-probe",
        "https://api.ipify.org",
    );
    let baseline_ipv6 = probe_baseline(
        "-6",
        "https://ip6.ping4u.cc/.well-known/ip-probe",
        "https://api6.ipify.org",
    );

    let mut raw_hosts = Vec::with_capacity(TRACE_HOSTS.len());
    for host in TRACE_HOSTS {
        let url = format!("https://{host}/cdn-cgi/trace");
        let v4 = fetch_text(Some("-4"), &url, PROBE_TIMEOUT_SECS).and_then(|b| parse_trace(&b));
        let v6 = fetch_text(Some("-6"), &url, PROBE_TIMEOUT_SECS).and_then(|b| parse_trace(&b));
        raw_hosts.push((host, v4, v6));
    }
    let (hosts, split_leak_detected, cross_host_country_mismatch) = evaluate_hosts(raw_hosts);

    let endpoints = API_ENDPOINTS
        .iter()
        .map(|url| probe_endpoint_latency(url))
        .collect();

    DiagnosticReport {
        proxy_vars,
        asymmetric_http_proxy,
        baseline_ipv4,
        baseline_ipv6,
        hosts,
        split_leak_detected,
        cross_host_country_mismatch,
        endpoints,
    }
}

fn json_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 2);
    out.push('"');
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn opt_json_str(val: &Option<String>) -> String {
    match val {
        Some(s) => json_escape(s),
        None => "null".to_string(),
    }
}

fn trace_to_json(sample: &Option<TraceSample>) -> String {
    match sample {
        Some(t) => format!(
            "{{\"ip\":{},\"loc\":{},\"colo\":{}}}",
            json_escape(&t.ip),
            json_escape(&t.loc),
            json_escape(&t.colo)
        ),
        None => "null".to_string(),
    }
}

fn render_json(report: &DiagnosticReport) -> String {
    let proxies = report
        .proxy_vars
        .iter()
        .map(|p| {
            format!(
                "{{\"key\":{},\"value\":{}}}",
                json_escape(&p.key),
                json_escape(&p.value_redacted)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let hosts = report
        .hosts
        .iter()
        .map(|h| {
            format!(
                "{{\"host\":{},\"ipv4\":{},\"ipv6\":{},\"ipv6Leak\":{}}}",
                json_escape(&h.host),
                trace_to_json(&h.ipv4),
                trace_to_json(&h.ipv6),
                h.ipv6_leak
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let endpoints = report
        .endpoints
        .iter()
        .map(|e| {
            format!(
                "{{\"url\":{},\"httpCode\":{},\"totalSecs\":{}}}",
                json_escape(&e.url),
                json_escape(&e.http_code),
                json_escape(&e.total_secs)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"tool\":\"ping4u-check\",\"readOnly\":true,\"proxyVars\":[{proxies}],\"asymmetricHttpProxy\":{},\"baseline\":{{\"ipv4\":{},\"ipv6\":{}}},\"hosts\":[{hosts}],\"splitLeakDetected\":{},\"crossHostCountryMismatch\":{},\"endpoints\":[{endpoints}],\"browserCheckUrl\":\"https://ping4u.cc/ip\"}}",
        report.asymmetric_http_proxy,
        opt_json_str(&report.baseline_ipv4),
        opt_json_str(&report.baseline_ipv6),
        report.split_leak_detected,
        report.cross_host_country_mismatch
    )
}

fn print_human(report: &DiagnosticReport) {
    println!("========================================================================");
    println!("  Ping4U Local AI Network Diagnostic (Rust CLI · Read-Only)");
    println!("  Browser WebRTC / DNS / 43-relay RTT check: https://ping4u.cc/ip");
    println!("========================================================================\n");

    println!("[1/4] Terminal Proxy Environment Variables");
    if report.proxy_vars.is_empty() {
        println!("  [INFO] No terminal proxy env vars set (normal for Clash/Surge TUN or transparent proxy;");
        println!("         verify actual egress countries in [2/4] and [3/4] below).");
    } else {
        for var in &report.proxy_vars {
            println!("  {:<14} = {}", var.key, var.value_redacted);
        }
        if report.asymmetric_http_proxy {
            println!("  [WARN] http_proxy is set without https_proxy/all_proxy; HTTPS AI endpoints may bypass proxy.");
        }
    }
    println!();

    println!("[2/4] Dual-Stack Egress Baseline (Zero-Log Reflection Probe)");
    println!(
        "  IPv4 egress : {}",
        report
            .baseline_ipv4
            .as_deref()
            .unwrap_or("unavailable / timed out")
    );
    match &report.baseline_ipv6 {
        Some(v6) => {
            println!("  IPv6 egress : {v6}");
            println!(
                "  [INFO] Both IPv4 and IPv6 are active. Inspecting target AI domains below..."
            );
        }
        None => println!("  IPv6 egress : none (no terminal IPv6 leak)"),
    }
    println!();

    println!("[3/4] Target AI Domains Real Egress (/cdn-cgi/trace, IPv4 vs IPv6)");
    println!(
        "  {:<22} {:<6} {:<6} {:<8} Observed IP",
        "Host", "Stack", "Loc", "Colo"
    );
    println!(
        "  {:<22} {:<6} {:<6} {:<8} -------------------------------",
        "----------------------", "------", "------", "--------"
    );
    for h in &report.hosts {
        match &h.ipv4 {
            Some(v4) => println!(
                "  {:<22} {:<6} {:<6} {:<8} {}",
                h.host,
                "IPv4",
                if v4.loc.is_empty() { "?" } else { &v4.loc },
                if v4.colo.is_empty() { "?" } else { &v4.colo },
                v4.ip
            ),
            None => println!(
                "  {:<22} {:<6} {:<6} {:<8} unreachable / blocked",
                h.host, "IPv4", "-", "-"
            ),
        }
        if let Some(v6) = &h.ipv6 {
            println!(
                "  {:<22} {:<6} {:<6} {:<8} {}",
                h.host,
                "IPv6",
                if v6.loc.is_empty() { "?" } else { &v6.loc },
                if v6.colo.is_empty() { "?" } else { &v6.colo },
                v6.ip
            );
        }
        if h.ipv6_leak {
            println!(
                "  [WARN] {}: IPv4 and IPv6 exited in different countries (Happy Eyeballs leak)!",
                h.host
            );
        }
    }
    if report.cross_host_country_mismatch {
        println!(
            "  [WARN] Target AI domains exited from different countries. Check split-tunnel rules:"
        );
        println!("         https://github.com/l0vest0rm/ping4u/tree/main/rules");
    }
    println!();

    println!("[4/4] AI API Endpoint Reachability & TLS Latency");
    println!("  {:<44} {:<8} {:<10}", "Endpoint", "HTTP", "Total(s)");
    println!(
        "  {:<44} {:<8} {:<10}",
        "--------------------------------------------", "------", "--------"
    );
    for e in &report.endpoints {
        println!("  {:<44} {:<8} {:<10}", e.url, e.http_code, e.total_secs);
    }
    println!();
    println!("Notes:");
    println!("  - HTTP 401/403/404 on bare API roots is normal for unauthenticated probes.");
    println!("  - WebRTC / DNS / 43-relay local RTT check -> https://ping4u.cc/ip");
    println!("  - Split-tunnel rules & Anti-Ban Runbook   -> https://github.com/l0vest0rm/ping4u");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("ping4u-check — Read-only cross-platform AI network & IPv6 leak diagnostic");
        println!("Usage: ping4u-check [--json]");
        return ExitCode::SUCCESS;
    }
    let json_mode = args.iter().any(|a| a == "--json");
    if Command::new(curl_bin()).arg("--version").output().is_err() {
        eprintln!(
            "Error: {} is required on PATH to run ping4u-check.",
            curl_bin()
        );
        return ExitCode::FAILURE;
    }

    let report = run_diagnostics();
    if json_mode {
        println!("{}", render_json(&report));
    } else {
        print_human(&report);
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_proxy_credentials_safely() {
        assert_eq!(
            redact_proxy_url("http://alice:secret@127.0.0.1:7890"),
            "http://***@127.0.0.1:7890"
        );
        assert_eq!(
            redact_proxy_url("socks5h://user:p@ss@proxy.local:1080/"),
            "socks5h://***@proxy.local:1080/"
        );
        assert_eq!(
            redact_proxy_url("http://127.0.0.1:7890"),
            "http://127.0.0.1:7890"
        );
    }

    #[test]
    fn parses_probe_json_and_cloudflare_trace() {
        assert_eq!(
            parse_json_ip("{\"ip\":\"203.0.113.9\",\"ip_version\":4}"),
            Some("203.0.113.9".to_string())
        );
        assert_eq!(parse_json_ip("{\"ip\":\"\"}"), None);

        let trace = "fl=21f\nh=claude.ai\nip=198.51.100.7\ncolo=SJC\nloc=US\n";
        assert_eq!(
            parse_trace(trace),
            Some(TraceSample {
                ip: "198.51.100.7".to_string(),
                loc: "US".to_string(),
                colo: "SJC".to_string(),
            })
        );
    }

    #[test]
    fn detects_ipv6_happy_eyeballs_and_cross_host_mismatches() {
        let v4_us = TraceSample {
            ip: "198.51.100.1".to_string(),
            loc: "US".to_string(),
            colo: "LAX".to_string(),
        };
        let v6_cn = TraceSample {
            ip: "2001:db8::1".to_string(),
            loc: "CN".to_string(),
            colo: "HKG".to_string(),
        };
        let v4_jp = TraceSample {
            ip: "198.51.100.2".to_string(),
            loc: "JP".to_string(),
            colo: "NRT".to_string(),
        };
        let (reports, split_leak, cross_mismatch) = evaluate_hosts(vec![
            ("claude.ai", Some(v4_us), Some(v6_cn)),
            ("chatgpt.com", Some(v4_jp), None),
        ]);
        assert!(split_leak);
        assert!(cross_mismatch);
        assert!(reports[0].ipv6_leak);
        assert!(!reports[1].ipv6_leak);
    }

    #[test]
    fn renders_valid_json_escaping() {
        let report = DiagnosticReport {
            proxy_vars: vec![ProxyVar {
                key: "HTTPS_PROXY".to_string(),
                value_redacted: "http://***@127.0.0.1:7890".to_string(),
            }],
            asymmetric_http_proxy: false,
            baseline_ipv4: Some("203.0.113.5".to_string()),
            baseline_ipv6: None,
            hosts: vec![],
            split_leak_detected: false,
            cross_host_country_mismatch: false,
            endpoints: vec![],
        };
        let json = render_json(&report);
        assert!(json.contains("\"tool\":\"ping4u-check\""));
        assert!(json.contains("\"browserCheckUrl\":\"https://ping4u.cc/ip\""));
        assert!(!json.contains("secret"));
    }
}
