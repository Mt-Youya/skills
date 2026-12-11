# Rust 规范

## 目的

为 Rust 单 crate 与 Cargo Workspace 项目给出结构、模块化组织、依赖、lint、风格与锁文件的默认做法。

## 适用范围

含 `Cargo.toml` 的项目。仓库形态规则见 [`../../repository-types/`](../../repository-types/)，
与 JS 混合时另见 [多语言 Monorepo](../../repository-types/multi-language-monorepo.md)。

## 规则

### 单 crate 还是 Workspace

- 单一库或单一可执行程序 SHOULD 使用单 crate；多个二进制共享少量代码时，
  MAY 先用 `src/bin/*.rs` + `src/lib.rs`，不急于拆 workspace。
- 出现以下任一情况时 SHOULD 使用 Workspace：需要独立发布的多个 crate；编译时间需要按 crate 切分；
  需要强制依赖方向（如 `core` 不得依赖 `server`）。
- 优先拆分小而聚焦的 crate（在满足 trait coherence 约束的前提下改善并行编译与依赖边界）；
  Workspace 根 SHOULD 是虚拟清单（只有 `[workspace]`，无 `[package]`），成员放 `crates/*`。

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

- 单元测试 SHOULD 写在被测模块内的 `#[cfg(test)] mod tests`（或同目录 `tests.rs`）。
- 模块文件 SHOULD 在一个 crate 内统一风格：推荐使用 `dir/mod.rs` 模块树结构（不与 `foo.rs` + `foo/` 混用）；
  使用 `dir/mod.rs` 风格时 SHOULD 启用 `clippy::self_named_module_files` 防止退化。

### 模块化组织与导入规范（参考 Google Rust Style Guide）

Cargo crate 遵循标准 Cargo 目录模块树（不套用 Google 文档中标注 `[chrome]` 的 Chromium 单目录平铺布局），
同时采用 Google Rust Style Guide 的通用代码组织规则：

- **非叶子模块保持纯结构化（SHOULD）**：`src/lib.rs`、父级 `mod.rs` 以及声明非测试子模块的 `.rs` 文件
  只保留 `mod` 声明与 `pub use` 重导出（至多少量串联胶水代码），避免在非叶子模块实现大段 API 或业务逻辑。
  仅包含 `#[cfg(test)] mod tests` 或跨语言绑定（如 `#[cxx::bridge]`）的模块仍视为叶子模块。
- **叶子模块按主类型命名（SHOULD）**：当叶子模块围绕单一主用户定义类型（如 `AuditReport`、`Error`）组织时，
  文件与模块名 SHOULD 与主类型对齐（`report.rs`、`error.rs`），不重复父目录前缀（避免 `audit/audit_report.rs`）。
- **禁止裸 glob 导入（SHOULD）**：`use foo::*;` 仅允许用于以下明确例外：
  1. 内联模块与测试中的 `use super::*;`；
  2. 枚举方法体或主要处理该枚举的函数内的 `use EnumName::*;`；
  3. 非叶子模块对外重导出子模块的 `pub use submodule::*;`；
  4. 私有跨语言命名空间合并。同时 SHOULD 避免自定义 `prelude` 模块。
- **单条 `use` 仅导入单一模块（SHOULD）**：对应 `imports_granularity = "Module"`，禁止在 `{...}` 内嵌套 `::`
  （推荐 `use foo::bar::{Bar, Baz};`，避免 `use foo::{Foo, bar::Bar};`）。
- **调用限定与作用域（SHOULD）**：调用跨模块顶层自由函数时 SHOULD 导入模块并以模块名限定调用
  （`mem::transmute(y)`、`walk::walk_tree(...)`）；类型与 trait SHOULD 导入后无限定使用
  （重名如 `io::Error` 可保留模块限定或重命名）；仅局部使用的 trait SHOULD 在函数体内导入。

### 库代码与业务代码分层及 API 卫生（参考 Google Rust Style Guide）

- **区分库代码与应用代码（SHOULD）**：面向复用与跨团队调用的库 crate（如 `core`/`kernel`），API 设计规则为强约束；
  单一应用或服务 crate 优先简洁直接，避免过早泛型化（如返回 `Vec<T>`、入参 `&[T]` 更清晰时可直接采用，少用 `impl Into<T>`）。
- **所有权与入参（SHOULD）**：优先唯一所有权与借用，避免非必要的 `Rc`/`Arc` 与替代借用的 `.clone()`；
  不可变入参优先使用 `&T`、`&[T]`、`&str`、`Option<&T>` 而非 `&Box<T>`、`&Vec<T>`、`&String`、`&Option<T>`；
  非显然布尔入参改用 `enum`；语义不同或易混淆的底层类型优先使用 newtype，多字段数据优先具名字段结构体而非元组。
- **Trait 与错误处理（SHOULD）**：优先 `#[derive()]` 与标准库 trait（`FromStr`、`Default`、`PartialEq` 等）；
  仅用于泛型约束、动态分发或扩展 trait（命名以 `Ext` 结尾）时才定义 trait，不把 trait 当作代码分组工具；
  全公开字段选项结构体实现 `Default`，实现 `len()` 时同时实现 `is_empty()`；
  按契约选择 `Option`（原因显然）、`Result`（可恢复且需上下文）与 `panic!`（不变量破坏/缺陷），禁止生产代码调用 `panic::catch_unwind`。
- **演进与实现约束（SHOULD）**：跨团队公开枚举与全公开字段结构体 SHOULD 标注 `#[non_exhaustive]`（匹配时显式列出已知分支再落入 `_`）；
  纯函数及错误/惰性类型 SHOULD 标注 `#[must_use]`；避免用宏替代常规 Rust 抽象；禁止在 `main()` 之前执行初始化代码（如 `ctor`）；
  禁用不稳定特性；用模式匹配替代先检查再 `unwrap()`，确需 panic 时用 `expect("原因")`；`assert!` 附带上下文说明；
  复杂或带副作用的迭代器链改写为显式 `for` 循环，不在 `for` 头部构造组合子链；多段拼接优先 `format!`/`write!`。

### Manifest 与依赖

- Workspace 根 MUST 显式设置 `resolver`（虚拟清单无法从 edition 推断）；edition 2024 对应 `resolver = "3"`。
- 成员共享的依赖 SHOULD 在 `[workspace.dependencies]` 声明，成员用 `dep.workspace = true` 继承。
- 共享元数据（`edition`、`license`、`rust-version`、`repository`）SHOULD 放 `[workspace.package]` 并继承。
- 内部 crate 之间 MUST 用 `path` 依赖；对外发布的内部依赖 MUST 同时写 `version`。
- 不对外发布的 crate SHOULD 设 `publish = false`。
- features MUST 是可叠加的（开启一个 feature 不能破坏另一个），SHOULD NOT 用 feature 表达互斥选项。
- `[profile.*]`、`[patch]` MUST 写在 workspace 根（成员中写了会被忽略）。

### Lint 与格式

- MUST 通过 `cargo fmt --all --check`；仓库根 SHOULD 提供 `rustfmt.toml`（推荐 `max_width = 100`，仅在手工对齐或生成代码处使用 `#[rustfmt::skip]`）。
- MUST 通过 `cargo clippy --workspace --all-targets -- -D warnings`（或团队明确的等价配置）。
- 共享 lint 配置 SHOULD 写在 `[workspace.lints]`（如 `unsafe_code = "warn"` / `"forbid"` 与 `clippy.self_named_module_files = "warn"`），成员写 `[lints] workspace = true`。
- 工具链 SHOULD 用 `rust-toolchain.toml` 固定 channel 或版本；MSRV SHOULD 写在 `rust-version`。
- 公开 API SHOULD 附带 `///` 文档注释（模块与库顶用 `//!`，不重复函数名本身），并记录 panic 条件；
  库代码 SHOULD NOT 使用 `unwrap()` / `expect()` 处理可恢复错误；`unsafe` 块 MUST 附 `// SAFETY:` 说明、公开抽象附 `# Safety` 文档与技术理由。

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

[workspace.lints.clippy]
self_named_module_files = "warn"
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

```rust
// crates/acme-core/src/lib.rs（非叶子模块仅负责模块声明与重导出）
pub mod config;
pub mod engine;

pub use config::Config;
pub use engine::Engine;
```

## 不推荐示例

- 每个成员各写一遍 `serde = "1.0.190"`，版本逐渐漂移。
- `crates/acme-core/Cargo.lock` 存在。
- 在成员 `Cargo.toml` 中配置 `[profile.release]`。
- feature `postgres` 与 `sqlite` 互斥，同时开启时编译失败。
- 在声明了多个业务子模块的 `lib.rs` / `mod.rs` 中直接堆砌数百行结构体与业务逻辑。
- 在叶子模块顶部写 `use crate::models::*;` 或跨模块嵌套 `use std::{fs, path::Path};`。

## 例外

需要独立工具链或依赖树隔离的工具（如 fuzz 目标）MAY 放在 workspace 外并 `exclude`，自带锁文件。
Google Rust Style Guide 中标注 `[chrome]` / `[Fuchsia]` 的平台规则仅适用于对应平台构建系统。

## 自动检查

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

- `repo_check.py` 检查：workspace 成员存在性、未声明的 crate 目录、成员内的 `Cargo.lock`、
  虚拟清单是否设置 `resolver`、二进制项目是否缺少 `Cargo.lock`。
- `repo-audit`（`repo-consolidation` Skill 配套 CLI）可进一步静态检查：`module-pairs`、
  `non-leaf-impl`、`rust-imports`、`prefix-repeat`、`line-limit`。

## 官方参考

核验日期：2026-12-12

- Google，Rust Style Guide：<https://google.github.io/styleguide/rustguide.html>
- Cargo，Workspaces：<https://doc.rust-lang.org/cargo/reference/workspaces.html>
- Cargo，Package Layout：<https://doc.rust-lang.org/cargo/guide/project-layout.html>
- Cargo，Features：<https://doc.rust-lang.org/cargo/reference/features.html>
- Cargo，Dependency Resolution（resolver 版本）：<https://doc.rust-lang.org/cargo/reference/resolver.html>
- Cargo，Cargo.toml vs Cargo.lock：<https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html>
- rustup，Toolchain file：<https://rust-lang.github.io/rustup/overrides.html#the-toolchain-file>
- Clippy：<https://doc.rust-lang.org/clippy/>
- Rust API Guidelines：<https://rust-lang.github.io/api-guidelines/>
