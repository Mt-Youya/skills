# TypeScript / JavaScript 规范

## 目的

为 TS/JS 项目给出与包管理器无关的清单、模块、导出和类型检查约定。
pnpm Workspace 的具体规则见 [工具规范：pnpm](../../tools/pnpm.md)。

## 适用范围

含 `package.json` 的项目，包括 Node.js 服务、CLI、库和前端应用。前端框架（React、Vue、Next.js 等）
的目录约定属于框架层，见 [`../../frameworks/`](../../frameworks/)。

## 规则

### 运行时与包管理器版本

- 项目 MUST 固定 Node.js 主版本（`.node-version` / `.nvmrc` / `engines.node` 至少一处），
  CI MUST 使用同一版本。
- 项目 MUST 用 `package.json` 的 `packageManager` 字段声明包管理器及版本（如 `pnpm@10.x.y`）。
- 一个依赖边界 MUST 只使用一种包管理器（见 [依赖与锁文件](../../general/dependencies-and-lockfiles.md)）。

### 清单

- 应用与不发布的包 MUST 设 `"private": true`，防止误发布。
- 可发布的库 MUST 显式声明 `exports`（或至少 `main` / `types`），只暴露公开入口；
  SHOULD 声明 `files` 白名单，避免把源码测试和配置一起发布。
- 模块格式 SHOULD 用 `"type": "module"`（ESM）；需要 CommonJS 兼容时在 `exports` 中用条件导出说明。
- `scripts` SHOULD 使用统一名称：`build`、`dev`、`test`、`lint`、`typecheck`、`format`。
  不需要的不写；同名脚本在各成员中语义一致。
- 运行时依赖 MUST 放 `dependencies`；构建、测试、类型工具 MUST 放 `devDependencies`；
  库的宿主依赖（如 React）SHOULD 放 `peerDependencies`。

### 源码与测试布局

- 源码 SHOULD 放 `src/`，构建产物 SHOULD 输出到 `dist/`（或框架默认目录）并被忽略。
- 测试 MAY 与源码同目录（`foo.test.ts`）或放 `test/` / `tests/`；同一仓库内 SHOULD 统一一种。
- 库 SHOULD NOT 让使用方 import 深层路径（`@acme/ui/src/internal/x`）；需要子入口时在 `exports` 声明。

### TypeScript

- TS 项目 MUST 开启 `strict`。
- 类型检查 MUST 作为独立门禁（`tsc --noEmit` 或项目引用 `tsc -b`），不能只依赖打包工具。
- Monorepo 中 SHOULD 提供共享基础 `tsconfig`（根目录或配置包），成员 `extends`。

### 格式与 Lint

- 项目 MUST 有一个格式化工具和一个 Lint 工具（如 Prettier / oxfmt / Biome，ESLint / oxlint / Biome），
  CI 以只检查模式运行。工具选择不做强制，但同一仓库 MUST 统一。

## 推荐示例

```json
{
  "name": "@acme/http-client",
  "version": "0.3.0",
  "type": "module",
  "exports": {
    ".": { "types": "./dist/index.d.ts", "import": "./dist/index.js" }
  },
  "files": ["dist"],
  "scripts": {
    "build": "tsc -p tsconfig.build.json",
    "test": "vitest run",
    "typecheck": "tsc --noEmit"
  },
  "devDependencies": { "typescript": "^5.9.0", "vitest": "^3.2.0" }
}
```

## 不推荐示例

- 应用的 `package.json` 没有 `"private": true`。
- `typescript` 写在 `dependencies` 中。
- 库没有 `exports`，下游直接 import `src/` 下的文件。
- `tsconfig.json` 中 `"strict": false` 且无说明。

## 例外

纯 JS 小工具 MAY 不使用 TypeScript；遗留 CommonJS 项目 MAY 保持 CJS，迁移计划写入 ADR。

## 自动检查

按项目实际脚本运行，例如：

```bash
pnpm install --frozen-lockfile
pnpm -r run typecheck
pnpm -r run lint
pnpm -r run test
```

`repo_check.py` 检查：`packageManager` 字段、Node 版本固定文件、应用包缺 `private`、多锁文件并存。

## 官方参考

核验日期：2026-12-11

- npm，package.json：<https://docs.npmjs.com/cli/configuring-npm/package-json>
- Node.js，Packages（`exports`、`type`）：<https://nodejs.org/api/packages.html>
- Node.js，Corepack / packageManager：<https://nodejs.org/api/corepack.html>
- TypeScript，TSConfig Reference：<https://www.typescriptlang.org/tsconfig/>
- TypeScript，Project References：<https://www.typescriptlang.org/docs/handbook/project-references.html>
