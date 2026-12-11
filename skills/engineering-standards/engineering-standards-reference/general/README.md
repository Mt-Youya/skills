# 通用工程规范

本目录定义不依赖任何语言、框架或构建工具的工程规则。语言生态约定写在
[`../languages/`](../languages/)，仓库组织方式写在 [`../repository-types/`](../repository-types/)，
框架约定写在 [`../frameworks/`](../frameworks/)。

## 分层与优先级

规则冲突时按以下顺序裁决（越靠前越优先）：

1. 项目内已记录的例外（ADR，见 [exceptions-and-adr.md](exceptions-and-adr.md)）；
2. 框架规范（仅对使用该框架的项目生效）；
3. 语言 / 工具规范；
4. 仓库形态规范；
5. 本目录的通用规范。

下层可以收紧上层规则；放宽通用规则中的 MUST 必须走例外流程。

## 规则级别

| 级别   | 含义                                                           |
| ------ | -------------------------------------------------------------- |
| MUST   | 必须遵守。违反视为缺陷，自动检查报 `error`。                   |
| SHOULD | 默认遵守。偏离需在 PR 或 README 中说明理由，检查报 `warning`。 |
| MAY    | 可选做法，按项目需要采用，检查最多报 `info`。                  |

## 文档索引

| 文档                                                           | 主题                                 |
| -------------------------------------------------------------- | ------------------------------------ |
| [repository-layout.md](repository-layout.md)                   | 仓库根目录与通用目录职责             |
| [naming.md](naming.md)                                         | 文件、目录、分支、包名的命名         |
| [documentation.md](documentation.md)                           | README、CONTRIBUTING、CHANGELOG、ADR |
| [testing.md](testing.md)                                       | 测试分层与组织                       |
| [configuration-and-secrets.md](configuration-and-secrets.md)   | 配置分层与密钥管理                   |
| [dependencies-and-lockfiles.md](dependencies-and-lockfiles.md) | 依赖引入与锁文件策略                 |
| [git-workflow.md](git-workflow.md)                             | 分支、提交、评审与合并               |
| [ci-quality-gates.md](ci-quality-gates.md)                     | CI 基础质量门禁                      |
| [security-and-licensing.md](security-and-licensing.md)         | 安全基线与许可证                     |
| [exceptions-and-adr.md](exceptions-and-adr.md)                 | 规范例外与架构决策记录               |

## 每份规范的统一结构

目的 → 适用范围 → 规则（MUST / SHOULD / MAY）→ 推荐示例 → 不推荐示例 → 例外 →
自动检查 → 官方参考（含核验日期）。新增规范时沿用此结构。
