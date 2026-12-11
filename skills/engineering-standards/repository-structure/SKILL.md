---
name: repository-structure
description: Designs or evaluates repository directory structure and produces a reviewed migration plan across languages and repository shapes (single project, monorepo, Cargo/pnpm/uv/Maven/Gradle/Go workspaces, multi-language monorepo). Use when the user asks how to organize a repo, whether to adopt a monorepo or workspace, where a new app/package/crate/module should live, how to split or merge projects, or says "设计目录结构", "调整仓库结构", "迁移到 monorepo". Moves files only after the user approves a written plan. Not for read-only inventory (use repository-analyzer) or single-ecosystem manifest fixes (use the language skills).
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# 仓库结构设计与迁移

基于仓库现状和规范，给出目录设计或调整方案；需要迁移时先产出计划并取得确认，再分步执行。

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。

## 何时使用

- 新仓库要确定目录结构；
- 已有仓库要新增应用 / 包 / crate / 模块，不确定放哪；
- 评估是否引入 Monorepo、workspace，或拆分 / 合并仓库；
- 多语言并存，需要划分各生态边界。

不适用：只想了解现状（`repository-analyzer`）；单生态的 manifest、依赖、lint 调整（语言 Skill）；
文件内部的代码重构。

## 执行前检查

1. 获取现状：已有 `repository-analyzer` 报告则复用，否则先执行其流程。
2. 读取 Agent 指令文件和 README 中的既有约定；既有约定与规范冲突时以既有约定为准，并列为待决事项。
3. 确认工作区是否干净（`git status`）；有未提交改动时，迁移前必须告知用户。
4. 明确用户目标：新建、局部新增，还是整体调整。

## 流程

1. **确定目标形态**：按 [仓库形态索引](../engineering-standards-reference/repository-types/README.md) 的“如何选择”判断。
   不为“将来可能”预建结构；小项目保持单项目。
2. **设计目录**：给出目标目录树，只列有内容的目录。每个顶层目录写一句职责。
   遵循 [仓库目录结构](../engineering-standards-reference/general/repository-layout.md) 与 [命名](../engineering-standards-reference/general/naming.md)。
3. **划分边界**：
   - 每种生态的 workspace 根与成员 glob（[Workspace](../engineering-standards-reference/repository-types/workspace.md)）；
   - 应用与可复用包的依赖方向（[Monorepo](../engineering-standards-reference/repository-types/monorepo.md)）；
   - 多语言时的契约目录与生成命令（[多语言 Monorepo](../engineering-standards-reference/repository-types/multi-language-monorepo.md)）。
4. **差异与迁移计划**（仅当需要移动现有文件时）：

   | 步骤 | 操作（git mv / 修改清单） | 影响的导入 / 路径 | 验证命令 | 可回退方式 |
   | ---- | ------------------------- | ----------------- | -------- | ---------- |

   每一步完成后仓库应可构建。把影响 CI、发布路径、包名的步骤单独标出。

5. **请求确认**：展示目标树、迁移计划和风险，等待用户明确同意。未同意前只交付方案。
6. **执行**（获批后）：按步骤用 `git mv` 移动以保留历史；更新 workspace 声明与引用路径；
   每步运行该生态的验证命令；失败即停止并报告。
7. **记录决策**：形态变化（如引入 monorepo、更换布局）写 ADR（[例外与 ADR](../engineering-standards-reference/general/exceptions-and-adr.md)）。

## 需读取的 references

- 必读：[仓库形态索引](../engineering-standards-reference/repository-types/README.md)、[仓库目录结构](../engineering-standards-reference/general/repository-layout.md)。
- 按涉及生态读取对应 [语言规范](../engineering-standards-reference/languages/README.md)。
- 本 Skill 的 [迁移检查清单](references/migration-checklist.md)：执行迁移前必读。

## 修改范围

- 方案阶段：只读。
- 执行阶段（获批后）允许：`git mv`、更新 workspace 声明、更新路径引用、更新 README 与 CI 路径过滤、新增 ADR。
- 禁止：未获批移动 / 删除 / 重命名文件；顺带升级依赖或修改锁文件中与迁移无关的条目；
  修改业务逻辑；删除用户未提交的改动；强制推送。

## 验证

- 每种受影响生态各自的构建与测试命令（见语言规范“自动检查”）；
- `python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>` 无新增 error；
- `git status` 显示的变更与计划一致。

## 输出格式

方案阶段：

```markdown
## 结构方案

**目标形态**：… （理由）
**目标目录树**：`text …`
**边界**：<生态 → workspace 根 / 成员>
**迁移计划**：<表格，或“无需迁移”>
**风险与待决事项**：…
**需要你确认**：<一句话>
```

执行阶段：逐步报告已完成步骤、验证结果、剩余步骤。

## 歧义与高风险

- 用户目标不清（“整理一下结构”）时，先给出两到三个规模不同的选项，各附代价。
- 移动涉及发布包名、公开导入路径、部署配置时，列为高风险并单独确认。
- 大规模迁移拆成多个可独立合并的 PR。
- 发现规范与仓库既有约定冲突时，不擅自“纠正”，列入待决事项。
