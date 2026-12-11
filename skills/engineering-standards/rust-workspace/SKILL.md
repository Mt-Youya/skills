---
name: rust-workspace
description: Creates, reviews, or adjusts Rust projects and Cargo workspaces — single crates, virtual manifests, members/exclude, resolver, workspace.package and workspace.dependencies inheritance, workspace.lints, rustfmt.toml, moduleful crate layout aligned with the Google Rust Style Guide (non-leaf mod.rs/lib.rs hubs, item-named leaf modules, import hygiene, library vs application crate boundaries), profiles, Cargo.lock placement, and fmt/clippy/test gates. Use when the user works on Cargo.toml, adds or moves a crate, converts a single crate into a workspace, reviews Rust crate layout against Google Rust Style Guide, asks "Cargo workspace 怎么组织", "新增 crate", "统一依赖版本", or when repository-analyzer reports Rust findings. Also covers the Rust side of a pnpm + Rust monorepo. Not for JS packages (use pnpm-monorepo), whole-repo layout decisions (use repository-structure), or repo-wide multi-file refactoring/deduplication (pair with repo-consolidation).
license: MIT
metadata:
  version: "0.2.0"
  language: "zh-CN"
  standards-baseline: "Cargo Reference; Google Rust Style Guide (https://google.github.io/styleguide/rustguide.html)"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# Rust 项目与 Cargo Workspace

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。

## 何时使用

- 新建 Rust 单 crate 或 Cargo workspace；
- 新增、移动、拆分 crate，或把单 crate 改造成 workspace；
- 统一依赖版本、edition、`[workspace.lints]`、`rustfmt.toml`、profile；
- 审查 `Cargo.toml` 与 crate 模块结构是否符合规范（含 Google Rust Style Guide 的非叶子模块、导入规范及库/应用分层）；
- pnpm + Rust 混合仓库中的 Rust 部分。

分工与不适用：JS/TS 包交由 `pnpm-monorepo`；是否采用 Monorepo 或跨语言目录整体调整交由 `repository-structure`；
大规模 crate 内部模块拆解、跨服务重复代码下沉与超长文件治理配合 `repo-consolidation`（及其 `repo-audit` CLI）执行；
具体业务框架（axum、tauri 等）的领域约定不在此范围。

## 执行前检查

1. 运行 `cargo --version`，记录工具链；查看 `rust-toolchain.toml`、`rust-version` 与 `rustfmt.toml`。
2. 定位 workspace 根：自当前目录向上第一个含 `[workspace]` 的 `Cargo.toml`；没有则为单 crate。
3. 运行 `cargo metadata --no-deps --format-version 1`（只读）获取实际成员，与 `members` / `exclude` 比较。
4. 检查是否存在多余的 `Cargo.lock`（成员目录内）或多个 workspace 根。
5. 混合仓库中确认 `pnpm-workspace.yaml` 的 glob 没有匹配 crate 目录。
6. 若本机已安装 `repo-audit`，可执行只读快检 `repo-audit --json scan --root <root> --checks module-pairs,non-leaf-impl,rust-imports` 掌握模块结构基线。

## 流程

1. **判断形态与 crate 粒度**：只有一个 crate 且无复用需求时保持单 crate；需要强制依赖方向（库 crate 与应用 crate 分层）、独立发布或加速并行编译时拆分小而聚焦的 workspace crate（注意遵守 trait coherence 边界）。
2. **根清单与风格基线**：
   - 多 crate 优先使用虚拟清单（根只有 `[workspace]`），并显式写 `resolver`（edition 2024 对应 `"3"`）；
   - `members` 使用明确 glob（如 `crates/*`），不需要的目录写入 `exclude`；
   - 共享元数据放 `[workspace.package]`，共享依赖放 `[workspace.dependencies]`；
   - 共享 lint 放 `[workspace.lints]`（如 `rust.unsafe_code`、采用 `dir/mod.rs` 模块树时启用 `clippy.self_named_module_files = "warn"`），并确认根目录 `rustfmt.toml`（如 `max_width = 100`）；
   - `[profile.*]`、`[patch]` 只写在根清单（成员中会被忽略）。
3. **成员清单**：用 `version.workspace = true`、`dep = { workspace = true }`、`[lints] workspace = true` 继承；
   成员内部互相依赖使用 `path` + 版本（需要发布时）。
4. **新增 crate 与模块化骨架**：
   - 在成员目录运行 `cargo new crates/<name> --lib`（或 `--bin`），确认已被 `members` 覆盖并补齐继承字段；
   - 遵循 Google Rust Style Guide 模块化结构：多子模块 crate 保持 `src/lib.rs` / 父级 `mod.rs` 仅做 `mod` 声明与 `pub use` 重导出，业务实现放进以主类型命名的叶子模块；`use` 保持单模块粒度并避免裸 glob 导入；区分库 crate（强 API 约束）与应用 crate（简洁直接）。
5. **锁文件**：workspace 只保留根部 `Cargo.lock` 并提交；库与应用都提交。
6. **运行门禁**（见“验证”）。
7. **记录**：偏离规范的地方（例如保留多个 workspace、非虚拟根包或平台例外）写 ADR。

## 需读取的 references

- 必读：[Rust 规范](../engineering-standards-reference/languages/rust/README.md)（含 Google Rust Style Guide 模块化组织与 API 卫生条款）。
- workspace 相关：[Workspace](../engineering-standards-reference/repository-types/workspace.md)。
- 混合仓库：[多语言 Monorepo](../engineering-standards-reference/repository-types/multi-language-monorepo.md)。
- 依赖策略：[依赖与锁文件](../engineering-standards-reference/general/dependencies-and-lockfiles.md)。

## 修改范围

- 允许：编辑 `Cargo.toml`（workspace 与成员）、`rustfmt.toml`、新增 crate 及其初始模块化骨架、更新 `rust-toolchain.toml`（经用户同意）、
  因清单变化而自然变化的 `Cargo.lock`。
- 禁止：`cargo update` 或升级依赖版本（除非用户明确要求）；删除 crate；移动目录（交给
  `repository-structure`，获批后执行）；关闭 lint 以通过门禁；未经要求顺带重构无关业务代码以“修复”既有警告。

## 验证

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo metadata --no-deps --format-version 1 > /dev/null
python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>
```

可选结构门禁（采用 `dir/mod.rs` 模块树且安装 `repo-audit` 时）：

```bash
cargo clippy --workspace --all-targets -- -W clippy::self_named_module_files
repo-audit --json scan --root <root> --checks module-pairs,non-leaf-impl,rust-imports --fail-on-findings
```

项目已有自定义门禁（`Makefile`、`justfile`、CI）时，以项目命令为准并说明差异。
`clippy -D warnings` 与 `repo-audit` 在既有项目中可能存在历史基线发现：先报告基线，不顺带修改无关业务代码。

## 输出格式

```markdown
## Rust 检查结果

**形态**：单 crate / 虚拟 workspace / 根包 workspace
**成员**：声明 N，实际 N，差异：…
**模块化结构与风格基线**：非叶子模块 / 导入规范 / rustfmt.toml / workspace.lints 概况
**改动**：<文件 → 摘要>
**门禁**：fmt ✅ / clippy ⚠️ 12 条既有警告 / test ✅ / repo-audit ✅（或未安装）
**偏离规范与理由**：…
**待确认**：…
```

## 歧义与高风险

- 根清单同时是包和 workspace（根包 workspace）：不擅自改为虚拟清单，说明利弊后由用户决定。
- 修改 `resolver` 或 edition 会改变特性解析与语义：列为高风险，单独确认，并运行全部测试。
- 多个独立 workspace 并存：先确认是否有意为之（例如不同目标平台），不合并。
- 涉及发布到 crates.io 的 crate 改名、版本调整或添加 `#[non_exhaustive]` 等公开 API 变更：必须确认。
