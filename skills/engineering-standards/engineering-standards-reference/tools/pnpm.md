# 工具规范：pnpm Workspace

## 目的

规定 pnpm Monorepo 的 workspace 声明、内部依赖、版本集中管理与任务执行方式。

## 适用范围

使用 pnpm 且有 `pnpm-workspace.yaml` 的仓库。通用 TS/JS 规则见
[TypeScript / JavaScript 规范](../languages/typescript-javascript/README.md)，
通用 workspace 规则见 [Workspace](../repository-types/workspace.md)。

## 规则

### MUST

- `pnpm-workspace.yaml` MUST 位于 workspace 根，与 `pnpm-lock.yaml` 同目录。
- `packages` 列出的 glob MUST 只匹配含 `package.json` 的 JS/TS 成员，MUST NOT 匹配 Cargo、Python、Go 等目录。
- 根 `package.json` MUST 设 `"private": true`，MUST 声明 `packageManager`。
- 内部依赖 MUST 使用 `workspace:` 协议（如 `"@acme/ui": "workspace:*"`），保证解析到本地成员。
- CI MUST 使用 `pnpm install --frozen-lockfile`。
- 成员目录 MUST NOT 有自己的 `pnpm-lock.yaml`。

### SHOULD

- 根 `package.json` SHOULD 只有 `devDependencies`（共享工具）和编排脚本，不承载产品运行时依赖。
- 多成员共用的依赖版本 SHOULD 用 catalog 集中声明（`pnpm-workspace.yaml` 的 `catalog:`），
  成员写 `"react": "catalog:"`。
- 批量执行 SHOULD 使用 pnpm 原生能力：`pnpm -r run <script>`、`pnpm --filter <selector> <cmd>`、
  `pnpm --filter "...[origin/main]"` 按变更选择。
- 幽灵依赖 SHOULD 被禁止：成员只能 import 自己声明的依赖；不要为了兼容开启全局 hoist，
  确需时在 `.npmrc` 写明原因。
- 成员分组 SHOULD 采用 `apps/*`（可运行）与 `packages/*`（可复用）。

### MAY

- MAY 引入 Turborepo / Nx 做任务缓存与拓扑编排，前提是 `pnpm -r` 已不满足需求，并记录 ADR。
  引入后，各成员脚本仍需可用 `pnpm --filter` 单独运行。
- MAY 使用 Changesets 管理多包版本与发布。

## 推荐示例

```yaml
# pnpm-workspace.yaml
packages:
  - "apps/*"
  - "packages/*"

catalog:
  typescript: ^5.9.0
  vitest: ^3.2.0
```

```json
// apps/web/package.json
{
  "name": "@acme/web",
  "private": true,
  "dependencies": { "@acme/ui": "workspace:*" },
  "devDependencies": { "typescript": "catalog:" }
}
```

## 不推荐示例

- `"@acme/ui": "^1.0.0"` 引用本地成员，安装时可能拉到 registry 上的同名包。
- 根 `package.json` 的 `dependencies` 放 `react`，成员靠提升“碰巧”能用。
- `packages: ["**"]`，把 `crates/`、`examples/` 里的 `package.json` 都卷进来。

## 例外

迁移中的仓库 MAY 暂留个别成员在 workspace 外（不列入 `packages`），需在 README 标注。

## 自动检查

```bash
pnpm install --frozen-lockfile
pnpm -r run lint
pnpm -r run test
```

`repo_check.py` 检查：`packages` glob 是否匹配到成员、匹配到的目录是否有 `package.json`、
是否匹配到 Cargo 目录、内部依赖是否使用 `workspace:` 协议、成员内锁文件。

## 官方参考

核验日期：2026-12-11

- pnpm，Workspace：<https://pnpm.io/workspaces>
- pnpm，pnpm-workspace.yaml：<https://pnpm.io/pnpm-workspace_yaml>
- pnpm，Catalogs：<https://pnpm.io/catalogs>
- pnpm，Filtering：<https://pnpm.io/filtering>
- Changesets：<https://github.com/changesets/changesets>
- Turborepo：<https://turborepo.com/docs>
