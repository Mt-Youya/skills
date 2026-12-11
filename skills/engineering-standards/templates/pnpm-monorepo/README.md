# pnpm workspace 模板

最小 pnpm monorepo：一个应用、一个内部包。

## 文件

- `package.json`：根清单：`private`、`packageManager`、递归 `test` 脚本
- `pnpm-workspace.yaml`：成员 glob：`apps/*`、`packages/*`
- `apps/web/`：示例应用，通过 `workspace:*` 依赖内部包
- `packages/ui/`：示例内部包，含 `node --test` 测试
- `.node-version`：Node 版本
- `.gitignore`：忽略 `node_modules/`、`dist/`、`.env`

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
pnpm install
pnpm test
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 把 `packageManager` 改成团队实际使用的 pnpm 精确版本。
- CI 中使用 `pnpm install --frozen-lockfile`。
- 需要 TypeScript、lint 等工具时再按需添加，模板不预设。

## 相关规范

- [TypeScript/JavaScript](../../engineering-standards-reference/languages/typescript-javascript/README.md)
- [pnpm](../../engineering-standards-reference/tools/pnpm.md)
- [Monorepo](../../engineering-standards-reference/repository-types/monorepo.md)
