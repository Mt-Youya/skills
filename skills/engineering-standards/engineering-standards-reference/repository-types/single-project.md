# 单项目仓库

## 目的

为只有一个可构建单元的仓库提供最简结构，避免过度设计。

## 适用范围

仓库根目录有且只有一个语言清单文件对应的项目（可附带 `scripts/`、`docs/` 等非产品目录）。

## 规则

### MUST

- 项目清单 MUST 位于仓库根目录。
- MUST 满足 [通用目录规范](../general/repository-layout.md) 的全部 MUST。

### SHOULD

- 源码与测试布局 SHOULD 直接遵循语言惯例（见 [`../languages/`](../languages/)），
  不额外包一层 `apps/` 或 `packages/`。
- 当出现第二个需要独立构建 / 发布的单元时，SHOULD 先评估是否真的需要放同一仓库，
  再按 [monorepo.md](monorepo.md) 迁移，迁移计划需评审。

### MAY

- 单项目内的辅助工具 MAY 作为同语言的子 target 存在（如 Rust `src/bin/`、
  Go `cmd/<tool>/`），不必拆成独立项目。

## 推荐示例

```text
acme-cli/
├── Cargo.toml
├── src/main.rs
└── tests/cli.rs
```

## 不推荐示例

```text
acme-cli/
├── apps/cli/Cargo.toml     # 只有一个项目却套 monorepo 结构
└── packages/               # 空目录
```

## 例外

预计近期确实会拆分的项目可以提前采用 workspace，但需在 README 说明计划。

## 自动检查

`repo_check.py` 识别形态为 `single-project`；若发现空的 `apps/`、`packages/`、`crates/` 报 `info`。

## 官方参考

核验日期：2026-12-11

- Cargo，Package Layout：<https://doc.rust-lang.org/cargo/guide/project-layout.html>
- Go，Organizing a Go module：<https://go.dev/doc/modules/layout>
