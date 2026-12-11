# 依赖与锁文件管理

## 目的

保证构建可复现，依赖引入有理由、可审计，升级可控。

## 适用范围

所有使用包管理器的项目。各生态的锁文件细节见语言规范。

## 规则

### MUST

- 应用程序与可部署服务 MUST 提交锁文件（`Cargo.lock`、`pnpm-lock.yaml`、`uv.lock` /
  `poetry.lock`、`go.sum`、Gradle 依赖锁 / Maven 固定版本）。
- 每个依赖管理边界 MUST 只有一个包管理器和一份锁文件；同一 JS 工作区内 MUST NOT 同时出现
  `pnpm-lock.yaml`、`package-lock.json`、`yarn.lock`。
- 不同生态的锁文件 MUST 由各自工具生成和更新，MUST NOT 手工编辑。
- CI MUST 以“锁文件不可变”模式安装依赖（如 `pnpm install --frozen-lockfile`、
  `cargo build --locked`、`uv sync --locked`），锁文件与清单不一致即失败。
- 依赖升级与功能改动 SHOULD 分开提交；锁文件的大规模变更 MUST 能追溯到对应的清单变更或升级说明。

### SHOULD

- 新增依赖前 SHOULD 评估：是否能用标准库或已有依赖完成、维护活跃度、许可证、传递依赖数量。
- 版本范围 SHOULD 使用生态默认写法（如 Cargo 的 caret、npm 的 `^`），由锁文件固定实际版本。
- Monorepo 内多个成员共用的依赖版本 SHOULD 集中声明（Cargo `[workspace.dependencies]`、
  pnpm catalog、Maven BOM / Gradle 版本目录）。
- SHOULD 使用自动化依赖更新工具（Dependabot、Renovate 等）定期提交升级 PR。
- 库项目 SHOULD 在 CI 中验证最低或最新兼容版本，避免锁文件掩盖下游会遇到的问题。

### MAY

- 库项目 MAY 提交锁文件（Cargo 当前默认建议提交）；是否提交在 README 或 ADR 中说明。
- MAY 使用私有镜像或代理仓库，但配置不得包含凭据。

## 推荐示例

```text
repo/
├── pnpm-lock.yaml      # 只管 JS/TS 工作区
├── Cargo.lock          # 只管 Cargo workspace
└── services/py-api/uv.lock
```

## 不推荐示例

```text
repo/
├── package-lock.json
├── pnpm-lock.yaml      # 两个 JS 包管理器并存
└── crates/a/Cargo.lock # workspace 成员内另有锁文件（应只在 workspace 根）
```

## 例外

迁移包管理器期间可短暂并存两份锁文件，需在 ADR 中写明截止日期。

## 自动检查

`repo_check.py` 检查：同一目录多个 JS 锁文件并存、应用缺少锁文件、
Cargo workspace 成员目录下多余的 `Cargo.lock`。

## 官方参考

核验日期：2026-12-11

- Cargo，Cargo.toml vs Cargo.lock：<https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html>
- pnpm，install `--frozen-lockfile`：<https://pnpm.io/cli/install>
- uv，Locking and syncing：<https://docs.astral.sh/uv/concepts/projects/sync/>
- Go，go.sum：<https://go.dev/ref/mod#go-sum-files>
- Gradle，Dependency Locking：<https://docs.gradle.org/current/userguide/dependency_locking.html>
