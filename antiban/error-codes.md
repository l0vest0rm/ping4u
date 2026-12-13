# 高频报错码与风控症状速查 SOP

> 在线排障问答库：[https://ping4u.cc/article/browse/questions](https://ping4u.cc/article/browse/questions) · 封禁与申诉专题：[wiki-09-suspension-appeal](https://ping4u.cc/article/wiki-09-suspension-appeal)

遇到报错时，**最忌讳在同一个脏节点、同一张卡或同一个受限会话里连续重试**——连续失败本身会被计入风控权重。先按下方表格定位根因，再执行对应排查步骤。

---

## 报错码 / 症状速查矩阵

| 报错 / 症状 | 常见平台 | 高概率根因 | 第一时间该做什么 |
|---|---|---|---|
| **`403 TOS_VIOLATION` / `Your account has been disabled`** | Claude / Claude Code | 高共享脏 IP、IPv6 泄漏、跨国跳节点、多人共享或触发合规策略 | 立刻停止在同节点登录其他号；保存账单与最后正常记录；按 [申诉清单](appeal-checklist.md) 评估申诉 |
| **`account_disabled` / `account_deactivated`** | OpenAI / ChatGPT | 批量/黑卡代充、拼车 Team 连坐、非支持地区长期登录或违规调用 | 排查近期是否换过低价代充或共享 Team；详见 [低价区与 Team 风险](https://ping4u.cc/article/chatgpt-cheap-region-team-risk) |
| **`phone_suspended` / 无法接收验证码** | Claude / OpenAI | 廉价接码平台号段被拉黑、同一号码绑定多账号或号码地区与 IP 明显冲突 | 停止重复触发验证码；排查号码来源与地区一致性，详见 [注册与地区 Wiki](https://ping4u.cc/article/wiki-02-register-region-kyc) |
| **`Region not supported` / `Unable to load site` / Cloudflare 1020** | 全平台 | 代理分流遗漏认证/API 域名、IPv6 走了本地直连、出口位于不支持地区 | 运行 `bash scripts/check_ai_network.sh` + 访问 [ping4u.cc/ip](https://ping4u.cc/ip) 排查分流与 IPv6；详见 [地区不支持排查](https://ping4u.cc/article/ai-region-not-supported-split-tunneling-ip-guide) |
| **Stripe `card_declined` / `do_not_honor` / `Your card has been declined`** | Claude / OpenAI / Cursor | 卡段（BIN）被风控、账单地址（AVS）与 IP 国家不匹配、余额不足预授权或短时间多次重试 | **立刻暂停重试 24 小时**；核对发卡行扣款记录、AVS 与节点地区；详见 [支付 BIN/AVS 避坑](payment-bin-avs.md) |
| **ChatGPT 明显降智 / 频繁限流 / PoW 校验变慢** | ChatGPT | 共享/高欺诈分 IP 触发静默降级、浏览器环境异常或额度策略触发 | 先到 [ping4u.cc/ip](https://ping4u.cc/ip) 体检出口纯净度；详见 [降智与限流修复指南](https://ping4u.cc/article/chatgpt-rate-limit-downgrade-fix-2026) |
| **Plus / Pro 订阅付款成功但账号未生效（`Plus missing`）** | ChatGPT / Claude | 苹果/Google 内购回执延迟、登录错邮箱（Google 登录 vs 密码登录分属两个账号）或支付被自动退回 | 先核对邮箱与登录方式、检查银行/App Store 扣款状态；详见 [ChatGPT Plus 消失排查](https://ping4u.cc/article/chatgpt-plus-missing) |
| **Claude Code 登录失败 / 额度异常** | Claude Code | 终端代理与浏览器出口不一致、OAuth 回调被拦截或套餐配额周期限制 | 确认终端代理环境变量与浏览器出口一致；详见 [Claude Code 订阅登录](https://ping4u.cc/article/claude-code-subscription-login) · [额度说明](https://ping4u.cc/article/claude-code-usage-limit) |

---

## 排查顺序黄金法则（3 分钟定位）

1. **先排网络**：运行 `bash scripts/check_ai_network.sh`，再用同一浏览器打开 [ping4u.cc/ip](https://ping4u.cc/ip)，排除 IPv6 泄漏、跨国分流和 DNS/WebRTC 冲突。
2. **再排客户端与登录态**：确认网页与 CLI 使用同一出口，清理冲突代理插件，核对是否误登成同名不同方式（Google / Apple / Email）账号；参考 [ChatGPT 登录排障](https://ping4u.cc/article/chatgpt-login-troubleshooting)。
3. **最后排支付与账号历史**：回溯最近 7 天是否更换过卡段、代充、共享 Team 或多设备异地登录。

---

## 相关专题

- [防封避坑总览 Runbook](README.md)
- [支付卡段 BIN / AVS 避坑指南](payment-bin-avs.md)
- [封号止损与申诉准备清单](appeal-checklist.md)
- [Claude 封号申诉指南（官网）](https://ping4u.cc/article/claude-account-appeal)
