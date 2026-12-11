---
name: rust-workspace
description: Creates, reviews, or adjusts Rust projects and Cargo workspaces — single crates, virtual manifests, members/exclude, resolver, workspace.package and workspace.dependencies inheritance, lints, profiles, Cargo.lock placement, and fmt/clippy/test gates. Use when the user works on Cargo.toml, adds or moves a crate, converts a single crate into a workspace, asks "Cargo workspace 怎么组织", "新增 crate", "统一依赖版本", or when repository-analyzer reports Rust findings. Also covers the Rust side of a pnpm + Rust monorepo. Not for JS packages (use pnpm-monorepo) or whole-repo layout decisions (use repository-structure).
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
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
- 统一依赖版本、edition、lints、profile；
- 审查 `Cargo.toml` 是否符合规范；
- pnpm + Rust 混合仓库中的 Rust 部分。

不适用：JS/TS 包（`pnpm-monorepo`）；是否采用 Monorepo、目录整体调整（`repository-structure`）；
crate 内部代码重构；具体框架（axum、tauri 等）的业务约定。

## 执行前检查

1. 运行 `cargo --version`，记录工具链；查看 `rust-toolchain.toml`、`rust-version`。
2. 定位 workspace 根：自当前目录向上第一个含 `[workspace]` 的 `Cargo.toml`；没有则为单 crate。
3. 运行 `cargo metadata --no-deps --format-version 1`（只读）获取实际成员，与 `members` / `exclude` 比较。
4. 检查是否存在多余的 `Cargo.lock`（成员目录内）或多个 workspace 根。
5. 混合仓库中确认 `pnpm-workspace.yaml` 的 glob 没有匹配 crate 目录。

## 流程

1. **判断形态**：只有一个 crate 且无复用需求时保持单 crate；多个 crate 共享依赖或需一起构建时用 workspace。
2. **根清单**：
   - 多 crate 优先使用虚拟清单（根只有 `[workspace]`），并显式写 `resolver`（edition 2024 对应 `"3"`）；
   - `members` 使用明确 glob（如 `crates/*`），不需要的目录写入 `exclude`；
   - 共享元数据放 `[workspace.package]`，共享依赖放 `[workspace.dependencies]`，lints 放 `[workspace.lints]`；
   - `[profile.*]`、`[patch]` 只写在根清单（成员中会被忽略）。
3. **成员清单**：用 `version.workspace = true`、`dep = { workspace = true }`、`[lints] workspace = true` 继承；
   成员内部互相依赖使用 `path` + 版本（需要发布时）。
4. **新增 crate**：在成员目录运行 `cargo new crates/<name> --lib`（或 `--bin`），确认已被 `members` 覆盖，
   再补齐继承字段。
5. **锁文件**：workspace 只保留根部 `Cargo.lock` 并提交；库与应用都提交。
6. **运行门禁**（见“验证”）。
7. **记录**：偏离规范的地方（例如保留多个 workspace）写 ADR。

## 需读取的 references

- 必读：[Rust 规范](../engineering-standards-reference/languages/rust/README.md)。
- workspace 相关：[Workspace](../engineering-standards-reference/repository-types/workspace.md)。
- 混合仓库：[多语言 Monorepo](../engineering-standards-reference/repository-types/multi-language-monorepo.md)。
- 依赖策略：[依赖与锁文件](../engineering-standards-reference/general/dependencies-and-lockfiles.md)。

## 修改范围

- 允许：编辑 `Cargo.toml`（workspace 与成员）、新增 crate、更新 `rust-toolchain.toml`（经用户同意）、
  因清单变化而自然变化的 `Cargo.lock`。
- 禁止：`cargo update` 或升级依赖版本（除非用户明确要求）；删除 crate；移动目录（交给
  `repository-structure`，获批后执行）；关闭 lint 以通过门禁；修改业务代码以“修复”警告（除非用户要求）。

## 验证

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo metadata --no-deps --format-version 1 > /dev/null
python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>
```

项目已有自定义门禁（`Makefile`、`justfile`、CI）时，以项目命令为准并说明差异。
`clippy -D warnings` 在既有项目中可能大量失败：先报告基线，不要顺带修复全部警告。

## 输出格式

```markdown
## Rust 检查结果

**形态**：单 crate / 虚拟 workspace / 根包 workspace
**成员**：声明 N，实际 N，差异：…
**改动**：<文件 → 摘要>
**门禁**：fmt ✅ / clippy ⚠️ 12 条既有警告 / test ✅
**偏离规范与理由**：…
**待确认**：…
```

## 歧义与高风险

- 根清单同时是包和 workspace（根包 workspace）：不擅自改为虚拟清单，说明利弊后由用户决定。
- 修改 `resolver` 或 edition 会改变特性解析与语义：列为高风险，单独确认，并运行全部测试。
- 多个独立 workspace 并存：先确认是否有意为之（例如不同目标平台），不合并。
- 涉及发布到 crates.io 的 crate 改名或版本：必须确认。
