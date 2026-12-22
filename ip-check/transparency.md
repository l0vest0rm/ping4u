# 透明化架构与隐私自查说明（`ping4u.cc/ip` 与中转测速）

本文档用于说明 [ping4u.cc/ip](https://ping4u.cc/ip) 与 [ping4u.cc/api-transit](https://ping4u.cc/api-transit) 在出口探测、延迟统计与页面商业边界上的真实实现口径，并给出打开浏览器 DevTools 自查的方法。

---

## 一、双栈反射探针：独立 Nginx，零日志落盘

浏览器端检测本机 IPv4 / IPv6 出口时，前端会分别向 `ip4.ping4u.cc` 和 `ip6.ping4u.cc` 的精确路径 `/.well-known/ip-probe` 发起只读 `GET` 请求。

该探针运行在独立 Nginx 配置上，**关闭访问日志与普通错误日志**，直接由 Nginx 内存返回当前 TCP 连接的 `$remote_addr` 与协议栈版本，不落盘、不写数据库、不种 Cookie：

```nginx
# 脱敏自生产配置 website/backend/deploy/probes/ip-probes.conf
server {
    listen 443 ssl;
    listen [::]:443 ssl;
    server_name ip4.ping4u.cc ip6.ping4u.cc;
    http2 on;

    access_log off;
    error_log /dev/null crit;
    default_type application/json;

    add_header Cache-Control "private, no-store" always;
    add_header Referrer-Policy no-referrer always;
    add_header X-Content-Type-Options nosniff always;
    add_header X-Robots-Tag "noindex, nofollow" always;

    location = /.well-known/ip-probe {
        if ($args != "") { return 400; }
        if ($request_method !~ ^(GET|HEAD|OPTIONS)$) { return 405; }
        if ($request_method = OPTIONS) { return 204; }
        if ($ping4u_probe_family = 0) { return 409; }
        return 200 '{"ip":"$remote_addr","ip_version":$ping4u_probe_family}';
    }
    location / { return 404; }
}
```

## 二、多路 AI 出口探测：浏览器直连目标站点

在 `/ip` 页面核对 Claude / ChatGPT / Grok / Anthropic / Cloudflare 出口地区时，探测请求由**你的浏览器直接发往目标域名**（如 `https://claude.ai/cdn-cgi/trace`、`https://chatgpt.com/cdn-cgi/trace`、`https://grok.com/cdn-cgi/trace`），`ping4u.cc` 服务端既不中转你的流量，也看不到你的账号登录态。

## 三、中转站延迟众包测速：仅聚合匿名小时桶，不存访客 IP

在 `/api-transit` 进行本地 RTT 测速时：
- 延迟请求同样由浏览器直接发往目标中转站公开地址；
- `POST /api/transit/{slug}/latency` 仅上报对应站点的匿名耗时样本，写入小时级聚合统计桶（仅保留最近 24 个有数据小时，覆盖至少 5 个样本才对外展示），**不落库访客 IP**；
- 接口防刷限流使用单实例内存滑窗（每 IP 60 秒最多 60 次），进程重启即清零，不落盘持久化。

## 四、3 步用 Chrome DevTools 亲自验证

1. 打开 [https://ping4u.cc/ip](https://ping4u.cc/ip)，按 `F12` 打开 **Network（网络）** 面板，勾选 `Preserve log`。
2. 点击「开始体检」，观察发出的请求目标：
   - 出口识别请求直接指向 `ip4.ping4u.cc/.well-known/ip-probe`、`ip6.ping4u.cc/.well-known/ip-probe` 及目标站点 `/cdn-cgi/trace`；
   - 确认请求头中**不携带**你的 OpenAI / Anthropic 凭证或 Cookie；
   - 确认无将本机私网 IP、WebRTC 原始候选地址或完整检测报告上传至 `ping4u.cc` 数据库的写入接口。
3. 如使用命令行脚本 [check_ai_network.sh](../scripts/check_ai_network.sh)，可在执行前直接对比官网与 GitHub 源码是否逐字节一致：
   ```bash
   diff -u <(curl -fsSL https://ping4u.cc/check.sh) \
     <(curl -fsSL https://raw.githubusercontent.com/l0vest0rm/ping4u/main/scripts/check_ai_network.sh)
   ```

## 五、商业中立与推广链接披露边界

- **排序与评分零竞价干预**：`/api-transit` 的倍率区间排序与 `/ip` 的纯净度/风险判断均不接受商家付费置顶或修改评分。
- **第三方推广链接显式隔离**：`/ip` 页面底部包含第三方代理服务的联盟推广模块（例如 `LokiProxy`），所有推广链接均独立分区展示、带 `rel="sponsored noopener noreferrer"` 标记，并明确提示“与 IP 检测结果无关”。
