---
name: pnpm-monorepo
description: Creates, reviews, or adjusts JavaScript/TypeScript repositories managed by pnpm — single packages and pnpm workspaces with pnpm-workspace.yaml, workspace protocol, catalogs, packageManager pinning, root vs package scripts, single lockfile, filtering, and type-check/lint/test gates. Use when the user edits pnpm-workspace.yaml or package.json, adds an app or package, unifies dependency versions, asks "pnpm monorepo 怎么组织", "新增前端包", or when repository-analyzer reports JS/TS findings. Also covers the JS side of a pnpm + Rust monorepo. Not for Rust crates (use rust-workspace), npm/yarn migration decisions without user approval, or framework-specific app conventions.
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# pnpm 单包与 Monorepo

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。

## 何时使用

- 新建 pnpm 单包项目或 pnpm workspace；
- 新增 app / package，调整 `pnpm-workspace.yaml`；
- 统一依赖版本（catalog）、内部依赖改用 `workspace:` 协议；
- 审查根与子包的 scripts、`packageManager`、锁文件；
- pnpm + Rust 混合仓库中的 JS 部分。

不适用：Rust 部分（`rust-workspace`）；从 npm / yarn 迁移到 pnpm（需用户决定，按
`repository-structure` 做计划）；Next.js、Vite 等框架内部约定；Turborepo / Nx 任务编排细节。

## 执行前检查

1. 读取根 `package.json` 的 `packageManager`、`engines`，以及 `.node-version` / `.nvmrc`；运行 `pnpm --version`。
2. 确认锁文件：只能有 `pnpm-lock.yaml`。同时存在 `package-lock.json` / `yarn.lock` 时停止并报告。
3. 读取 `pnpm-workspace.yaml` 的 `packages` glob，列出匹配到的含 `package.json` 的目录。
4. 运行 `pnpm ls -r --depth -1`（只读）对照实际成员。
5. 混合仓库中确认 glob 不会匹配 crate 或 Python 项目目录。
6. 读取仓库 Agent 指令中的门禁命令（例如项目规定用 `npx tsc --noEmit` 而非 `pnpm build`）。

## 流程

1. **判断形态**：一个可发布 / 可部署单元时保持单包；多个应用或共享包时使用 workspace。
2. **workspace 声明**：`pnpm-workspace.yaml` 只列真实存在的目录模式（如 `apps/*`、`packages/*`）；
   不使用 `**` 这类会扫进无关目录的模式。
3. **根 `package.json`**：`"private": true`；固定 `packageManager`；只放跨包脚本与共享开发工具。
4. **内部依赖**：使用 `workspace:*`（或 `workspace:^`）；共享第三方版本可放 `catalog:`。
5. **新增包**：在约定目录创建 `package.json`（含作用域名、`private` 或发布字段、`type`、`exports`），
   运行 `pnpm install` 更新锁文件。
6. **脚本**：子包脚本名保持一致（`build` / `test` / `lint` / `typecheck`），根脚本用 `pnpm -r` 或 `--filter` 调用。
7. **运行门禁**（见“验证”）。

## 需读取的 references

- 必读：[TypeScript / JavaScript 规范](../engineering-standards-reference/languages/typescript-javascript/README.md)、
  [pnpm 工具规范](../engineering-standards-reference/tools/pnpm.md)。
- workspace：[Workspace](../engineering-standards-reference/repository-types/workspace.md)、[Monorepo](../engineering-standards-reference/repository-types/monorepo.md)。
- 混合仓库：[多语言 Monorepo](../engineering-standards-reference/repository-types/multi-language-monorepo.md)。

## 修改范围

- 允许：编辑 `pnpm-workspace.yaml`、`package.json`、`tsconfig*.json`；新增包；运行 `pnpm install`
  使锁文件反映清单变化。
- 禁止：`pnpm update` / 升级依赖（除非用户要求）；删除或手改 `pnpm-lock.yaml`；切换包管理器；
  修改 `.npmrc` 中的 registry 与认证配置；移动包目录（交给 `repository-structure`）。

## 验证

```bash
pnpm install --frozen-lockfile
pnpm -r --if-present run typecheck
pnpm -r --if-present run lint
pnpm -r --if-present run test
python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>
```

项目规定了其他命令时以项目为准（例如本仓库禁止 `pnpm build`）。
`--frozen-lockfile` 失败说明清单与锁文件不一致，报告给用户，不要改用 `--no-frozen-lockfile` 绕过。

## 输出格式

```markdown
## pnpm 检查结果

**形态**：单包 / workspace（N 个包）
**packageManager**：pnpm@x.y.z（与本机 x.y.z 一致 / 不一致）
**成员**：glob 匹配 N，pnpm 识别 N，差异：…
**改动**：<文件 → 摘要>
**门禁**：install ✅ / typecheck ✅ / lint ⚠️ / test ✅
**待确认**：…
```

## 歧义与高风险

- `packageManager` 指向不存在或与本机不同的版本：报告差异，不擅自修改。
- 发现多种锁文件：不删除任何一个，询问用户以哪个为准。
- 修改发布包的 `name`、`exports`、`main` 会影响下游：列为高风险并确认。
- 依赖提升（`shamefully-hoist`、`public-hoist-pattern`）相关问题：先说明原因，不用全局提升掩盖缺失依赖。
