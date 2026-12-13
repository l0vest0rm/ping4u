# 海外 AI 防封避坑总览 Runbook（ChatGPT / Claude / Gemini）

> 在线每日更新 Wiki：[https://ping4u.cc/article](https://ping4u.cc/article) · 每日风控简报：[wiki-daily-brief](https://ping4u.cc/article/wiki-daily-brief) · 在线 IP 体检：[https://ping4u.cc/ip](https://ping4u.cc/ip)

海外 AI 账号遭遇封禁、降智、拒付或登录阻断，几乎很少是“单一玄学原因”，绝大多数都落在 **IP/ASN、客户端指纹、支付卡段、使用行为** 四个可排查维度内。

---

## 一、四维风控模型与快速定位表

| 维度 | 核心风险因子 | 常见触发场景 | 首选排查路径 |
|---|---|---|---|
| **1. 网络与 IP / ASN** | 高共享脏机场、IPv6 Happy Eyeballs 泄漏、登录/业务/支付跨国分流、非支持地区 | 注册秒封、登录 403、地区不支持、CLI 报错 | [IP 检测与泄漏排查](../ip-check/README.md) · [在线体检](https://ping4u.cc/ip) |
| **2. TLS 与浏览器指纹** | 频繁切换浏览器/无痕/插件冲突、WebRTC/DNS 与出口地区冲突、异常自动化特征 | 无限 Cloudflare 人机验证、登录循环、ChatGPT 降智 | [IP/DNS/WebRTC 深度排查](https://ping4u.cc/article/chatgpt-claude-ip-purity-dns-webrtc-leak-check) |
| **3. 支付卡段 BIN / AVS** | 高风控虚拟卡段、账单地址（AVS）与出口国家不匹配、低价区代充/黑卡/拼车 Team | Stripe `card_declined`、扣款后秒封、订阅掉会员 | [支付卡段与避坑指南](payment-bin-avs.md) |
| **4. 账号行为与并发速率** | 多人共享登录、短时间跨国登录、自动化高频刷接口、敏感内容/违约调用 | `403 TOS_VIOLATION`、`account_disabled`、额度骤降 | [高频报错码速查](error-codes.md) · [申诉核对清单](appeal-checklist.md) |

---

## 二、常见症状 → 直接跳转对应 SOP

- 遇到 **`403 TOS_VIOLATION`、`account_disabled`、`phone_suspended`、Stripe 拒付、明显降智** → 直接看 [高频报错码速查表](error-codes.md)
- 准备**绑卡、续费、选区或评估第三方代充/Team 拼车风险** → 直接看 [支付 BIN/AVS 避坑指南](payment-bin-avs.md)
- 账号**已经被封或误封，准备写申诉工单** → 直接看 [封号止损与申诉核对清单](appeal-checklist.md)
- 重点用 **Claude / Claude Code**，想系统降风险 → 阅读 [Claude 与 Claude Code 防封实战指南](https://ping4u.cc/article/claude-and-claude-code-anti-ban-practical-guide)

---

## 三、Ping4U 完整防封 Wiki 索引（持续更新）

如需查阅最新风控变化与细分专题，可直接对照官网 11 篇结构化 Wiki：

| 章节 | 主题 | 官网直达 |
|---|---|---|
| **Wiki 01** | 网络与 IP 环境规范 | [wiki-01-network-env](https://ping4u.cc/article/wiki-01-network-env) |
| **Wiki 02** | 注册、地区选择与 KYC | [wiki-02-register-region-kyc](https://ping4u.cc/article/wiki-02-register-region-kyc) |
| **Wiki 03** | 支付方式与订阅管理 | [wiki-03-payment-subscription](https://ping4u.cc/article/wiki-03-payment-subscription) |
| **Wiki 04** | 登录异常与访问排查 | [wiki-04-login-access](https://ping4u.cc/article/wiki-04-login-access) |
| **Wiki 05** | 账号安全与防关联 | [wiki-05-account-security](https://ping4u.cc/article/wiki-05-account-security) |
| **Wiki 06** | 额度限制与降智排查 | [wiki-06-quota-downgrade](https://ping4u.cc/article/wiki-06-quota-downgrade) |
| **Wiki 07** | CLI 工具与代理配置 | [wiki-07-tools-cli-proxy](https://ping4u.cc/article/wiki-07-tools-cli-proxy) |
| **Wiki 08** | 多设备与共享账号风险 | [wiki-08-multi-device-sharing](https://ping4u.cc/article/wiki-08-multi-device-sharing) |
| **Wiki 09** | 封禁原因分析与申诉流程 | [wiki-09-suspension-appeal](https://ping4u.cc/article/wiki-09-suspension-appeal) |
| **Wiki 10** | 账单异常与退款处理 | [wiki-10-billing-refund](https://ping4u.cc/article/wiki-10-billing-refund) |
| **Wiki 11** | 平台风控政策动向 | [wiki-11-policy-trends](https://ping4u.cc/article/wiki-11-policy-trends) |
| **日报** | 每日风控与政策简报 | [wiki-daily-brief](https://ping4u.cc/article/wiki-daily-brief) |
