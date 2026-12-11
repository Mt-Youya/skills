# 迁移检查清单

迁移执行前逐项确认，执行中逐步勾选。

## 执行前

- [ ] 用户已明确批准目标目录树和迁移计划。
- [ ] 工作区干净，或用户确认可以在当前改动上继续。
- [ ] 已在新分支上操作。
- [ ] 已记录迁移前各生态门禁命令的结果（作为基线，区分既有失败与迁移引入的失败）。
- [ ] 已列出所有引用待移动路径的位置：
  - workspace 声明（`Cargo.toml` members、`pnpm-workspace.yaml`、`settings.gradle`、`<modules>`、`go.work`、`[tool.uv.workspace]`）；
  - 路径依赖（Cargo `path`、`workspace:` 只按包名解析通常无需改、Python path 依赖、Gradle `project(":x")`）；
  - TS `tsconfig` 的 `references` / `paths`；
  - CI 路径过滤、缓存键、工作目录；
  - Dockerfile、部署脚本、文档链接、`CODEOWNERS`。

## 每一步

- [ ] 用 `git mv` 移动（保留历史），不要复制后删除。
- [ ] 同一步内更新所有引用。
- [ ] 运行受影响生态的构建与测试。
- [ ] 锁文件只因路径变化而变化（检查 diff，不应出现版本变化）。

## 完成后

- [ ] `repo_check.py` 无新增 error。
- [ ] README 的目录说明与命令已更新。
- [ ] 必要时新增 ADR。
- [ ] 报告中列出：已移动路径映射、仍需人工处理的事项（外部引用、发布流程）。

## 常见陷阱

- Cargo：成员移动后，旧路径仍被 `exclude` 或 path 依赖引用；`Cargo.lock` 中的路径源会变化，属正常。
- pnpm：移动后需重新 `pnpm install` 更新链接，锁文件 `importers` 键名随路径变化。
- Gradle：项目路径（`:apps:web`）与目录路径不同步，需要同时改 `include` 和 `projectDir`。
- Go：移动包会改变导入路径，需要批量更新 import；跨模块移动要同步 `go.mod`。
- Python：src layout 迁移后需确认测试从已安装包导入，而不是从工作目录。
