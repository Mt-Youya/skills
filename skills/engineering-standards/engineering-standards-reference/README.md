# 规范索引

本目录是全部规则的唯一事实来源。Skills、模板和检查脚本只引用这里的规则，不另写一份。

## 分层

| 层       | 目录                                            | 内容                                   |
| -------- | ----------------------------------------------- | -------------------------------------- |
| 通用     | [general/](general/README.md)                   | 与语言无关的工程规则、规则级别、优先级 |
| 仓库形态 | [repository-types/](repository-types/README.md) | 单项目、Monorepo、Workspace、多语言    |
| 语言     | [languages/](languages/README.md)               | Rust、TS/JS、Python、Java、Go          |
| 框架     | [frameworks/](frameworks/README.md)             | 仅对使用该框架的项目生效               |
| 工具     | [tools/](tools/README.md)                       | 可替换的工具（pnpm、uv/Poetry 等）     |

规则冲突时的优先级与 MUST / SHOULD / MAY 定义见 [general/README.md](general/README.md)。

## 按项目类型快速查找

| 项目类型               | 必读                                                                                                                            |
| ---------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| 纯 Rust 单 crate       | general → [single-project](repository-types/single-project.md) → [rust](languages/rust/README.md)                               |
| Cargo Workspace        | general → [workspace](repository-types/workspace.md) → [rust](languages/rust/README.md)                                         |
| pnpm Monorepo          | general → [monorepo](repository-types/monorepo.md) → [ts-js](languages/typescript-javascript/README.md) → [pnpm](tools/pnpm.md) |
| pnpm + Rust 混合       | 上两行全部 + [multi-language-monorepo](repository-types/multi-language-monorepo.md)                                             |
| Python                 | general → [python](languages/python/README.md) → [env managers](tools/python-env-managers.md)                                   |
| Java（Maven / Gradle） | general → [java](languages/java/README.md)（用 Spring Boot 时加 [spring-boot](frameworks/spring-boot.md)）                      |
| Go                     | general → [go](languages/go/README.md)                                                                                          |

## 维护约定

- 每份规范使用统一结构：目的、适用范围、规则、推荐示例、不推荐示例、例外、自动检查、官方参考（含核验日期）。
- 修改官方参考时更新核验日期；工具大版本变化时复查相关规则。
- 新增语言：在 `languages/<lang>/README.md` 建立，更新本索引和 `languages/README.md`。
