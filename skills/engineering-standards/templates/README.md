# 模板

各仓库形态的最小骨架。每个模板只含能构建、能测试的必要文件，不建空目录，不预设框架。

| 模板                                      | 形态              | 主要文件                                           |
| ----------------------------------------- | ----------------- | -------------------------------------------------- |
| [rust-single](rust-single/)               | 单 crate          | `Cargo.toml`、`src/main.rs`                        |
| [rust-workspace](rust-workspace/)         | Cargo workspace   | 虚拟清单、`crates/core/`                           |
| [pnpm-monorepo](pnpm-monorepo/)           | pnpm workspace    | `pnpm-workspace.yaml`、`apps/web/`、`packages/ui/` |
| [pnpm-rust-monorepo](pnpm-rust-monorepo/) | pnpm + Cargo 混合 | 两套 workspace 清单、`apps/web/`、`crates/core/`   |
| [python-project](python-project/)         | Python src layout | `pyproject.toml`、`src/app/`、`tests/`             |
| [java-maven](java-maven/)                 | Maven 单模块      | `pom.xml`、`src/main/java/`                        |
| [java-gradle](java-gradle/)               | Gradle 单模块     | `build.gradle.kts`、版本目录                       |
| [go-project](go-project/)                 | Go 模块           | `go.mod`、`cmd/app/`、`internal/`                  |

## 用法

1. 选定模板，把目录内容（不含模板 README）复制到新仓库。
2. 替换示例名称，写项目自己的 README。
3. 运行模板 README 中的验证命令和 `repo_check.py`。

模板本身不含 LICENSE 和 CI 配置：许可证由项目决定，CI 示例见 [CI 接入](../engineering-governance/references/ci-integration.md)。
