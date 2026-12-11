# 多语言 Monorepo

## 目的

在同一仓库中并存多种语言和构建系统时，防止依赖管理、锁文件和任务入口互相混淆，
并让跨语言边界显式、可验证。

## 适用范围

仓库中存在两种及以上生态的清单（如 `pnpm-workspace.yaml` + `Cargo.toml`，
或再加 `pyproject.toml`、`go.mod`、`pom.xml`）。同时适用 [monorepo.md](monorepo.md) 与 [workspace.md](workspace.md)。

## 规则

### MUST

- 每种生态 MUST 由其原生工具管理：pnpm Workspace 只管理 JS/TS 成员，Cargo Workspace 只管理
  Cargo packages，Python、Go、Java 同理。任何生态的工具 MUST NOT 被用来声明或安装另一生态的依赖。
- 每种生态的锁文件 MUST 独立存在、由各自工具更新；一个 PR 中锁文件的变化 MUST 对应该生态清单的变化。
- 跨语言边界 MUST 有文档：接口形式（HTTP / gRPC / FFI / WASM / CLI / 生成代码）、
  契约文件位置、生成命令、谁是事实来源。
- 生成代码 MUST 能用文档化命令重新生成；若提交生成结果，CI MUST 校验其与源契约一致。
- 根 README MUST 列出每种生态的根目录、工具版本和原生命令。

### SHOULD

- 每种生态 SHOULD 有清晰的根位置。两种常见做法，任选其一并在 README 说明：
  1. 共用仓库根：根目录同时有 `pnpm-workspace.yaml` 和 `Cargo.toml`，成员分在 `apps/`、`packages/`、`crates/`；
  2. 分区子根：如 `js/`、`rust/` 各自是 workspace 根。
- 跨语言契约 SHOULD 放在语言中立的位置（如 `proto/`、`schemas/`、`openapi/`），
  不放在某一语言成员内部。
- CI SHOULD 按变更路径分派：只改 `crates/**` 时只跑 Rust 门禁；改契约目录时跑所有消费方；
  改根配置或 CI 本身时跑全量。
- 根级任务入口 SHOULD 只编排各生态原生命令（如 `pnpm -r test` 与 `cargo test --workspace`），
  不把 Rust 构建伪装成 npm 包依赖。
- 构建产物目录 SHOULD 分开（Cargo `target/`、JS `dist/`），并都被忽略。

### MAY

- JS 成员 MAY 通过 npm 包形式消费 Rust 构建产物（如 napi-rs、wasm-pack 产出的包），
  此时该包在 pnpm workspace 中是一个 JS 成员，其 Rust 源码仍属于 Cargo workspace。
- MAY 使用跨语言构建工具（Bazel、Pants、Nx 插件等），需 ADR 说明理由与维护成本。

## 推荐示例

```text
repo/
├── README.md               # 列出 pnpm / Cargo 根、版本、命令
├── package.json            # 根：只有 devDependencies 与编排 scripts
├── pnpm-workspace.yaml     # packages: apps/*, packages/*
├── pnpm-lock.yaml
├── Cargo.toml              # [workspace] members = ["crates/*"]
├── Cargo.lock
├── rust-toolchain.toml
├── proto/                  # 语言中立契约
├── apps/web/               # JS，消费 packages/core-wasm
├── packages/core-wasm/     # JS 包装层，构建时调用 wasm-pack 编译 crates/core
└── crates/core/            # Rust 源码
```

CI 路径分派示意：

| 变更路径                                           | 运行门禁              |
| -------------------------------------------------- | --------------------- |
| `crates/**`, `Cargo.*`, `rust-toolchain.toml`      | Rust + 依赖它的 JS 包 |
| `apps/**`, `packages/**`, `pnpm-*`, `package.json` | JS                    |
| `proto/**`                                         | 所有生成与消费方      |
| `.github/**` 或其他根配置                          | 全量                  |

## 不推荐示例

- `pnpm-workspace.yaml` 包含 `crates/*`，或在 `crates/core/` 放一个仅为“跑脚本”的 `package.json`
  并把它注册为 JS 成员，却不发布 JS 产物。
- 根 `package.json` 的 `postinstall` 隐式运行 `cargo build`，导致 JS 安装依赖 Rust 工具链。
- TS 类型手写一份、Rust 结构体再写一份，没有共同契约或校验。

## 例外

小型混合项目（例如单个 Rust CLI 附带一个文档站）MAY 不引入任何 workspace，
各自作为单项目放在子目录中，只需 README 说明。

## 自动检查

`repo_check.py` 识别形态为 `multi-language-monorepo`，并检查：
pnpm workspace 是否匹配到 Cargo 目录、各生态锁文件位置、根 README 是否提到每种已检测生态、
是否存在 CI 配置。路径分派规则需人工评审 CI 配置。

## 官方参考

核验日期：2026-12-11

- pnpm，Workspace：<https://pnpm.io/workspaces>
- Cargo，Workspaces：<https://doc.rust-lang.org/cargo/reference/workspaces.html>
- wasm-pack：<https://rustwasm.github.io/docs/wasm-pack/>
- NAPI-RS：<https://napi.rs/>
- GitHub Actions，paths 过滤：<https://docs.github.com/en/actions/writing-workflows/workflow-syntax-for-github-actions#onpushpull_requestpull_request_targetpathspaths-ignore>
