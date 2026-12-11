# 配置与密钥管理

## 目的

让同一份代码在不同环境中通过配置切换行为，并确保密钥不进入版本库。

## 适用范围

所有项目的运行时配置、构建配置和 CI 配置。

## 规则

### MUST

- 密钥（令牌、密码、私钥、连接串中的凭据）MUST NOT 提交到仓库，包括历史提交、测试数据和示例。
- 本地密钥文件（如 `.env`、`*.pem`、`credentials.json`）MUST 被忽略文件覆盖。
- 一旦密钥被提交，MUST 视为泄露并立即吊销轮换；删除文件或改写历史不能替代轮换。
- 配置项 MUST 有明确来源优先级（例如：命令行 > 环境变量 > 配置文件 > 内置默认），并在文档中说明。
- CI 中的密钥 MUST 通过平台的密钥存储注入，MUST NOT 打印到日志。

### SHOULD

- 仓库 SHOULD 提供不含真实值的示例文件（如 `.env.example`），列出全部所需变量及说明。
- 程序 SHOULD 在启动时校验必需配置，缺失时给出明确错误，而不是运行到中途失败。
- 环境差异 SHOULD 通过配置表达，而不是在代码中按环境名分支。
- 默认值 SHOULD 安全：默认关闭调试接口、默认最小权限。

### MAY

- MAY 使用密钥管理服务（云 KMS、Vault 等）或加密后的配置文件（如 SOPS），并在 ADR 中记录选择。
- MAY 使用 pre-commit 密钥扫描工具作为补充。

## 推荐示例

```text
.env.example      # 提交：DATABASE_URL=postgres://user:password@localhost/app
.env              # 不提交：被 .gitignore 覆盖
```

## 不推荐示例

```python
API_KEY = "sk-live-..."               # 硬编码密钥
if os.environ["ENV"] == "prod": ...   # 用环境名分支代替配置
```

## 例外

公开的测试专用假凭据（如本地容器默认密码）MAY 出现在示例中，但需注明仅用于本地。

## 自动检查

`repo_check.py` 检查：已跟踪的 `.env` 等常见密钥文件名、忽略文件是否覆盖 `.env`。
不做内容级密钥扫描，建议在 CI 另接专用扫描工具。

## 官方参考

核验日期：2026-12-11

- The Twelve-Factor App，Config：<https://12factor.net/config>
- GitHub Docs，Secret scanning：<https://docs.github.com/en/code-security/secret-scanning/introduction/about-secret-scanning>
- OWASP，Secrets Management Cheat Sheet：<https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html>
