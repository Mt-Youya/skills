# Rust 规范

## 目的

为 Rust 单 crate 与 Cargo Workspace 项目给出结构、依赖、lint 与锁文件的默认做法。

## 适用范围

含 `Cargo.toml` 的项目。仓库形态规则见 [`../../repository-types/`](../../repository-types/)，
与 JS 混合时另见 [多语言 Monorepo](../../repository-types/multi-language-monorepo.md)。

## 规则

### 单 crate 还是 Workspace

- 单一库或单一可执行程序 SHOULD 使用单 crate；多个二进制共享少量代码时，
  MAY 先用 `src/bin/*.rs` + `src/lib.rs`，不急于拆 workspace。
- 出现以下任一情况时 SHOULD 使用 Workspace：需要独立发布的多个 crate；编译时间需要按 crate 切分；
  需要强制依赖方向（如 `core` 不得依赖 `server`）。
- Workspace 根 SHOULD 是虚拟清单（只有 `[workspace]`，无 `[package]`），成员放 `crates/*`。

### 布局（MUST 遵循 Cargo 约定）

| 路径           | 内容                         |
| -------------- | ---------------------------- |
| `src/lib.rs`   | 库根                         |
| `src/main.rs`  | 默认二进制                   |
| `src/bin/*.rs` | 额外二进制                   |
| `tests/*.rs`   | 集成测试（只能访问公开 API） |
| `benches/`     | 基准测试                     |
| `examples/`    | 可运行示例                   |
| `build.rs`     | 构建脚本（仅在确需时使用）   |

- 单元测试 SHOULD 写在被测模块内的 `#[cfg(test)] mod tests`。
- 模块文件 SHOULD 在一个 crate 内统一风格：`foo.rs` + `foo/` 子模块（2018+ 风格）或 `foo/mod.rs`，不混用。

### Manifest 与依赖

- Workspace 根 MUST 显式设置 `resolver`（虚拟清单无法从 edition 推断）；edition 2024 对应 `resolver = "3"`。
- 成员共享的依赖 SHOULD 在 `[workspace.dependencies]` 声明，成员用 `dep.workspace = true` 继承。
- 共享元数据（`edition`、`license`、`rust-version`、`repository`）SHOULD 放 `[workspace.package]` 并继承。
- 内部 crate 之间 MUST 用 `path` 依赖；对外发布的内部依赖 MUST 同时写 `version`。
- 不对外发布的 crate SHOULD 设 `publish = false`。
- features MUST 是可叠加的（开启一个 feature 不能破坏另一个），SHOULD NOT 用 feature 表达互斥选项。
- `[profile.*]`、`[patch]` MUST 写在 workspace 根（成员中写了会被忽略）。

### Lint 与格式

- MUST 通过 `cargo fmt --all --check`。
- MUST 通过 `cargo clippy --workspace --all-targets -- -D warnings`（或团队明确的等价配置）。
- 共享 lint 配置 SHOULD 写在 `[workspace.lints]`，成员写 `[lints] workspace = true`。
- 工具链 SHOULD 用 `rust-toolchain.toml` 固定 channel 或版本；MSRV SHOULD 写在 `rust-version`。
- 库代码 SHOULD NOT 使用 `unwrap()` / `expect()` 处理可恢复错误；`unsafe` 块 MUST 附 `// SAFETY:` 说明。

### 锁文件

- 二进制 / 服务 MUST 提交 `Cargo.lock`。库 SHOULD 提交（Cargo 当前默认），并在 CI 中另行验证依赖更新。
- `Cargo.lock` MUST 只存在于 workspace 根。CI 构建 MUST 使用 `--locked`。

## 推荐示例

```toml
# Cargo.toml（虚拟 workspace）
[workspace]
resolver = "3"
members = ["crates/*"]

[workspace.package]
edition = "2024"
license = "MIT OR Apache-2.0"
rust-version = "1.85"

[workspace.dependencies]
serde = { version = "1", features = ["derive"] }
acme-core = { path = "crates/acme-core" }

[workspace.lints.rust]
unsafe_code = "warn"
```

```toml
# crates/acme-cli/Cargo.toml
[package]
name = "acme-cli"
version = "0.1.0"
edition.workspace = true
license.workspace = true
publish = false

[dependencies]
acme-core.workspace = true
serde.workspace = true

[lints]
workspace = true
```

## 不推荐示例

- 每个成员各写一遍 `serde = "1.0.190"`，版本逐渐漂移。
- `crates/acme-core/Cargo.lock` 存在。
- 在成员 `Cargo.toml` 中配置 `[profile.release]`。
- feature `postgres` 与 `sqlite` 互斥，同时开启时编译失败。

## 例外

需要独立工具链或依赖树隔离的工具（如 fuzz 目标）MAY 放在 workspace 外并 `exclude`，自带锁文件。

## 自动检查

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

`repo_check.py` 检查：workspace 成员存在性、未声明的 crate 目录、成员内的 `Cargo.lock`、
虚拟清单是否设置 `resolver`、二进制项目是否缺少 `Cargo.lock`。

## 官方参考

核验日期：2026-12-11

- Cargo，Workspaces：<https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Cargo，Package Layout：<https://doc.rust-lang.org/cargo/guide/project-layout.html>
- Cargo，Features：<https://doc.rust-lang.org/cargo/reference/features.html>
- Cargo，Dependency Resolution（resolver 版本）：<https://doc.rust-lang.org/cargo/reference/resolver.html>
- Cargo，Cargo.toml vs Cargo.lock：<https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html>
- rustup，Toolchain file：<https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file>
- Clippy：<https://doc.rust-lang.org/clippy/>
- Rust API Guidelines：<https://rust-lang.github.io/api-guidelines/>
