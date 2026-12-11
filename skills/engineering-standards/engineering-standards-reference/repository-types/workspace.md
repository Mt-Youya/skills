# Workspace 与多 Workspace 共存

## 目的

规定包管理器 workspace 声明与实际成员的一致性，以及多个 workspace 在同一仓库内的边界。

## 适用范围

使用以下任一机制的仓库：

| 生态   | 声明位置                                          | 锁文件位置                |
| ------ | ------------------------------------------------- | ------------------------- |
| Cargo  | 根 `Cargo.toml` 的 `[workspace] members`          | workspace 根 `Cargo.lock` |
| pnpm   | `pnpm-workspace.yaml` 的 `packages`               | 同目录 `pnpm-lock.yaml`   |
| uv     | `pyproject.toml` 的 `[tool.uv.workspace] members` | 同目录 `uv.lock`          |
| Maven  | 父 `pom.xml` 的 `<modules>`                       | 无（版本固定在 POM）      |
| Gradle | `settings.gradle(.kts)` 的 `include(...)`         | 可选依赖锁文件            |
| Go     | `go.work` 的 `use`                                | 各模块 `go.sum`           |

## 规则

### MUST

- workspace 声明的每个成员路径 MUST 存在且包含对应清单。
- 包含清单、看起来应属于 workspace 的目录 MUST 要么被声明为成员，要么被显式排除
  （如 Cargo `exclude`、pnpm `!` 模式），不能处于“既不在也不排除”的状态。
- 每个 workspace MUST 只有一份锁文件，位于 workspace 根；成员目录 MUST NOT 有自己的锁文件。
- 一个 workspace MUST 只管理其生态的成员：pnpm workspace 只包含 `package.json` 成员，
  Cargo workspace 只包含 Cargo package。
- 两个同生态 workspace MUST NOT 嵌套（例如 Cargo workspace 成员内再声明 `[workspace]`），
  除非显式 `exclude` 并独立维护。

### SHOULD

- 同生态在仓库中 SHOULD 只有一个 workspace。确需多个（如独立发布节奏的工具链）时，
  在 README 说明各自根目录与边界。
- 成员 SHOULD 用 glob 声明（`crates/*`、`packages/*`），减少遗漏。
- 共享依赖版本 SHOULD 由 workspace 统一声明（见各语言规范）。
- Go 的 `go.work` SHOULD 视为本地开发便利；是否提交需在 README 说明，CI 应能在无 `go.work` 时构建发布单元。

### MAY

- 不同生态的 workspace MAY 共用同一个根目录（如根目录同时有 `Cargo.toml` 与
  `pnpm-workspace.yaml`），前提是遵守 [multi-language-monorepo.md](multi-language-monorepo.md)。

## 推荐示例

```toml
# Cargo.toml（workspace 根）
[workspace]
resolver = "3"
members = ["crates/*"]
exclude = ["crates/experimental-sandbox"]
```

```yaml
# pnpm-workspace.yaml
packages:
  - "apps/*"
  - "packages/*"
```

## 不推荐示例

```yaml
packages:
  - "apps/*"
  - "crates/*" # pnpm workspace 去匹配 Rust 目录
```

```text
crates/core/Cargo.lock   # workspace 成员内残留锁文件
```

## 例外

示例、fixtures 或测试数据中的清单文件不属于 workspace，应放在明确的
`examples/`、`fixtures/`、`testdata/` 目录下并（必要时）显式排除。

## 自动检查

`repo_check.py` 检查：声明成员是否存在且有清单、未声明的成员候选目录、
成员目录中的多余锁文件、pnpm 声明是否匹配到非 JS 目录。

## 官方参考

核验日期：2026-12-11

- Cargo，Workspaces：<https://doc.rust-lang.org/cargo/reference/workspaces.html>
- pnpm，pnpm-workspace.yaml：<https://pnpm.io/pnpm-workspace_yaml>
- uv，Workspaces：<https://docs.astral.sh/uv/concepts/projects/workspaces/>
- Maven，Multi-module：<https://maven.apache.org/guides/mini/guide-multiple-modules.html>
- Gradle，Multi-project builds：<https://docs.gradle.org/current/userguide/multi_project_builds.html>
- Go，Workspaces：<https://go.dev/ref/mod#workspaces>
