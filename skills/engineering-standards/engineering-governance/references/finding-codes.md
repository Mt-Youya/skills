# 发现代码说明

`repo_check.py` 每条发现包含 `level`、`code`、`message`、`path`、`rule`（规范文件相对 `engineering-standards-reference/` 的路径）。
级别：`error` 对应 MUST，`warning` 对应 SHOULD，`info` 对应 MAY 或提示。
新增或修改规则时，同步更新本表与 `scripts/_checks.py`。

## 通用

| 代码                   | 级别           | 含义                                                                              | 规范                                                                              |
| ---------------------- | -------------- | --------------------------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| `readme-missing`       | error          | 根目录缺少 README                                                                 | [documentation](../../engineering-standards-reference/general/documentation.md)                         |
| `readme-too-short`     | warning        | 根 README 少于 200 字符                                                           | 同上                                                                              |
| `readme-no-commands`   | info           | 根 README 未提到构建或测试命令                                                    | 同上                                                                              |
| `gitignore-missing`    | warning        | 根目录缺少 `.gitignore`                                                           | [repository-layout](../../engineering-standards-reference/general/repository-layout.md)                 |
| `gitignore-env`        | info           | `.gitignore` 未忽略 `.env`                                                        | [configuration-and-secrets](../../engineering-standards-reference/general/configuration-and-secrets.md) |
| `license-missing`      | warning / info | 缺少许可证文件；根 `package.json` 为 private 时降为 info                          | [security-and-licensing](../../engineering-standards-reference/general/security-and-licensing.md)       |
| `ci-missing`           | warning        | 未发现 CI 配置                                                                    | [ci-quality-gates](../../engineering-standards-reference/general/ci-quality-gates.md)                   |
| `secret-file-tracked`  | error          | 疑似密钥 / 环境文件被 Git 跟踪（只按文件名判断，不读内容；`.example` 等后缀除外） | [configuration-and-secrets](../../engineering-standards-reference/general/configuration-and-secrets.md) |
| `artifact-tracked`     | warning        | `node_modules/`、`target/`、`dist/` 等被 Git 跟踪                                 | [repository-layout](../../engineering-standards-reference/general/repository-layout.md)                 |
| `case-conflict`        | error          | 路径仅大小写不同                                                                  | [naming](../../engineering-standards-reference/general/naming.md)                                       |
| `adr-name`             | warning        | ADR 文件名不符合 `NNNN-title.md`                                                  | [exceptions-and-adr](../../engineering-standards-reference/general/exceptions-and-adr.md)               |
| `empty-monorepo-dir`   | info           | 单项目仓库存在空的 `apps/`、`packages/`、`crates/` 等                             | [single-project](../../engineering-standards-reference/repository-types/single-project.md)              |
| `git-unavailable`      | info           | 非 Git 仓库或 git 不可用，跳过已跟踪文件检查                                      | —                                                                                 |
| `manifest-parse-error` | error          | 清单文件无法解析（TOML / JSON / XML）                                             | —                                                                                 |

## Workspace 与锁文件

| 代码                           | 级别            | 含义                                                           | 规范                                                                                   |
| ------------------------------ | --------------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------- |
| `workspace-member-missing`     | error           | 声明的成员模式未匹配到任何目录                                 | [workspace](../../engineering-standards-reference/repository-types/workspace.md)                             |
| `workspace-member-no-manifest` | error / warning | 匹配到的目录缺少清单；pnpm / npm glob 为 warning，其余为 error | 同上                                                                                   |
| `workspace-member-undeclared`  | warning         | 目录含清单但未被声明或排除                                     | 同上                                                                                   |
| `member-lockfile`              | error           | workspace 成员目录内有多余锁文件                               | [dependencies-and-lockfiles](../../engineering-standards-reference/general/dependencies-and-lockfiles.md)    |
| `multiple-js-lockfiles`        | error           | 同一目录多个 JS 锁文件                                         | 同上                                                                                   |
| `multiple-python-lockfiles`    | warning         | 同一目录多个 Python 锁文件                                     | [python-env-managers](../../engineering-standards-reference/tools/python-env-managers.md)                    |
| `pnpm-glob-matches-cargo`      | error           | pnpm `packages` glob 匹配到 Cargo crate 目录                   | [multi-language-monorepo](../../engineering-standards-reference/repository-types/multi-language-monorepo.md) |
| `mixed-ecosystem-dir`          | info            | 同一子目录同时是多个生态的项目                                 | 同上                                                                                   |

## 语言

| 代码                                   | 级别    | 含义                                            | 规范                                                                                |
| -------------------------------------- | ------- | ----------------------------------------------- | ----------------------------------------------------------------------------------- |
| `cargo-virtual-no-resolver`            | error   | Cargo 虚拟清单未设置 `workspace.resolver`       | [rust](../../engineering-standards-reference/languages/rust/README.md)                                    |
| `cargo-lock-missing`                   | warning | 二进制 crate 或 workspace 根缺少 `Cargo.lock`   | 同上                                                                                |
| `package-manager-missing`              | warning | 顶层 `package.json` 未设置 `packageManager`     | [typescript-javascript](../../engineering-standards-reference/languages/typescript-javascript/README.md)  |
| `node-version-unpinned`                | info    | 未固定 Node 版本                                | 同上                                                                                |
| `js-lockfile-missing`                  | warning | 顶层 JS 项目缺少锁文件                          | [dependencies-and-lockfiles](../../engineering-standards-reference/general/dependencies-and-lockfiles.md) |
| `workspace-root-not-private`           | warning | pnpm / npm workspace 根未设置 `"private": true` | [pnpm](../../engineering-standards-reference/tools/pnpm.md)                                               |
| `pnpm-internal-not-workspace-protocol` | warning | 内部依赖未使用 `workspace:` 协议                | 同上                                                                                |
| `pyproject-missing`                    | warning | 只有 `setup.py`，没有 `pyproject.toml`          | [python](../../engineering-standards-reference/languages/python/README.md)                                |
| `pyproject-no-project`                 | info    | `pyproject.toml` 无 `[project]` 表              | 同上                                                                                |
| `requires-python-missing`              | warning | `[project]` 未声明 `requires-python`            | 同上                                                                                |
| `python-lockfile-missing`              | info    | 独立 Python 项目没有锁文件                      | [python-env-managers](../../engineering-standards-reference/tools/python-env-managers.md)                 |
| `maven-gradle-both`                    | warning | 同一目录同时有 Maven 与 Gradle 构建文件         | [java](../../engineering-standards-reference/languages/java/README.md)                                    |
| `maven-wrapper-missing`                | warning | 顶层 Maven 项目没有 `mvnw`                      | 同上                                                                                |
| `gradle-wrapper-missing`               | warning | 顶层 Gradle 项目没有 `gradlew`                  | 同上                                                                                |
| `java-src-layout`                      | info    | 非聚合模块缺少 `src/main` / `src/test`          | 同上                                                                                |
| `go-module-missing`                    | error   | `go.mod` 缺少 `module` 指令                     | [go](../../engineering-standards-reference/languages/go/README.md)                                        |
| `go-sum-missing`                       | error   | `go.mod` 有 `require` 但缺少 `go.sum`           | 同上                                                                                |
| `go-src-dir`                           | info    | Go 模块下存在 `src/` 目录                       | 同上                                                                                |

## 扫描范围

跳过：以 `.` 开头的目录、`node_modules`、`target`、`build`、`dist`、`out`、`vendor`、`venv`、`__pycache__`、
`bin`、`obj`，以及测试夹具目录 `fixtures`、`__fixtures__`、`testdata`、`test-fixtures`。
其他示例目录用 `--exclude` 排除，例如 `--exclude 'examples/*'`。
本仓库的模板骨架不是独立项目，检查本仓库时应加
`--exclude 'skills/engineering-standards/templates'`。

## 已知局限

- `pnpm-workspace.yaml` 用简化解析器读取 `packages` 字段，不支持 YAML 锚点等高级语法。
- Gradle `include` 用正则提取，动态生成的项目列表无法识别。
- 形态判定基于标志文件；结论需结合 `shape_reasons` 人工确认。
