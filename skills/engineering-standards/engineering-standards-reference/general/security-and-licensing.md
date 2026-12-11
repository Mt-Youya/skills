# 安全与许可证基础要求

## 目的

建立每个项目都应满足的最低安全与合规基线，不替代专门的安全评审。

## 适用范围

所有仓库。对外发布或处理用户数据的项目需在此基础上增加专项要求。

## 规则

### MUST

- 对外发布的仓库 MUST 在根目录提供许可证文件（`LICENSE` 或 `LICENSE-*`），
  并在各清单中声明一致的许可证标识（SPDX 表达式）。
- 引入依赖 MUST 确认其许可证与项目许可证兼容；不确定时 MUST 停止并询问负责人。
- 已知高危漏洞的依赖 MUST 在合入前升级、替换或记录豁免理由与期限。
- 密钥管理 MUST 遵守 [configuration-and-secrets.md](configuration-and-secrets.md)。
- 外部输入（网络请求、文件、命令行参数、环境变量）MUST 在边界处校验。

### SHOULD

- 对外项目 SHOULD 提供 `SECURITY.md`，说明漏洞报告渠道。
- CI SHOULD 运行生态对应的漏洞扫描（如 `cargo audit` / `cargo deny`、`pnpm audit`、
  `pip-audit`、`govulncheck`、OWASP Dependency-Check）。
- 发布产物 SHOULD 可追溯到具体提交；条件允许时生成 SBOM。
- 最小权限：CI 令牌、部署账号、服务账号 SHOULD 只授予所需权限。

### MAY

- MAY 采用许可证白名单策略（如 `cargo deny` 的 licenses 配置）。
- MAY 签名提交或发布产物。

## 推荐示例

```toml
# Cargo.toml
[package]
license = "MIT OR Apache-2.0"
```

```json
// package.json
{ "license": "MIT" }
```

## 不推荐示例

- 仓库有 `LICENSE`（MIT），但 `package.json` 写 `"license": "ISC"`。
- 复制粘贴第三方代码而不保留其版权声明。

## 例外

内部私有仓库 MAY 不提供开源许可证文件，但清单中 SHOULD 标注为私有
（如 `"private": true`、`publish = false`）。

## 自动检查

`repo_check.py` 检查：存在清单但缺少许可证文件时报 `warning`（若清单标注私有则降为 `info`）。

## 官方参考

核验日期：2026-12-11

- SPDX License List：<https://spdx.org/licenses/>
- GitHub Docs，Adding a security policy：<https://docs.github.com/en/code-security/getting-started/adding-a-security-policy-to-your-repository>
- OWASP Top 10：<https://owasp.org/www-project-top-ten/>
- OpenSSF Scorecard：<https://github.com/ossf/scorecard>
