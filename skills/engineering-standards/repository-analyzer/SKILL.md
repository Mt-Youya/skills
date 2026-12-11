---
name: repository-analyzer
description: Read-only analysis of an existing repository to identify languages, build tools, frameworks, workspaces, project boundaries, and repository shape (single project, workspace, monorepo, multi-language monorepo). Use when the user asks what a repo is made of, which standards apply, before restructuring or adding a workspace, or says "分析仓库", "识别项目结构", "这是什么形态的仓库". Produces a structured report only; never edits files. Not for designing a new layout (use repository-structure) or fixing ecosystem-specific issues (use rust-workspace, pnpm-monorepo, python-project, java-project, go-project).
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# 仓库分析（只读）

识别仓库中实际存在的语言、构建工具、workspace、项目边界和仓库形态，并给出适用的规范清单。
本 Skill 不修改任何文件。

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。
检查脚本位于 `../engineering-governance/scripts/repo_check.py`，缺失时按清单手工识别。

## 何时使用

- 用户想知道仓库由哪些项目组成、属于哪种形态、该遵循哪些规范；
- 其他 Skill（`repository-structure`、各语言 Skill）开始前需要事实基础；
- 接手陌生仓库、准备重构、准备引入 workspace 之前。

不适用：设计新目录结构（用 `repository-structure`）；修改 manifest 或修复具体问题（用对应语言 Skill）。

## 执行前检查

1. 确认分析根目录（默认当前仓库根）；仓库很大时询问是否只分析子目录。
2. 读取仓库内 Agent 指令文件（`AGENTS.md`、`CLAUDE.md` 等）和根 README，了解既有约定。
3. 确认 `python3` 可用；不可用时跳到第 3 步手工识别。

## 流程

1. **运行脚本获取初步结果**（只读）：

   ```bash
   python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root> --format json
   ```

2. **核对脚本结果**：脚本基于标志文件推断，可能遗漏或误判。抽查 `projects` 中每个清单文件，
   确认 workspace 成员、示例 / fixtures 中的清单是否被误当作项目。
3. **手工补充**（脚本缺失或需更细信息时）。按下表查找标志文件，跳过 `node_modules/`、`target/`、
   `.venv/`、`build/`、`dist/`、`.git/`：

   | 生态   | 标志文件                                                       |
   | ------ | -------------------------------------------------------------- |
   | Rust   | `Cargo.toml`（含 `[workspace]` 即 workspace 根）、`Cargo.lock` |
   | JS/TS  | `package.json`、`pnpm-workspace.yaml`、各类锁文件              |
   | Python | `pyproject.toml`、`setup.py`、`uv.lock`、`poetry.lock`         |
   | Java   | `pom.xml`、`build.gradle(.kts)`、`settings.gradle(.kts)`       |
   | Go     | `go.mod`、`go.work`                                            |

4. **识别框架**（只报告证据，不推测）：依据依赖声明判断，如 `spring-boot-starter-*`、`next`、`django`、
   `fastapi`、`axum`。没有直接证据的不写。
5. **判定形态**：按 [仓库形态索引](../engineering-standards-reference/repository-types/README.md) 归类为
   `single-project` / `workspace` / `monorepo` / `multi-language-monorepo`，写出判断依据。
6. **映射规范**：按 [规范索引](../engineering-standards-reference/README.md) 的“按项目类型快速查找”列出必读规范。
7. **汇总发现**：脚本的 error / warning / info 原样保留级别，补充人工发现时标注“人工”。

## 需读取的 references

- 必读：[规范索引](../engineering-standards-reference/README.md)、[仓库形态索引](../engineering-standards-reference/repository-types/README.md)。
- 判定 workspace 一致性时：[Workspace](../engineering-standards-reference/repository-types/workspace.md)。
- 多语言时：[多语言 Monorepo](../engineering-standards-reference/repository-types/multi-language-monorepo.md)。

## 修改范围

- 允许：读取文件、运行只读命令（`repo_check.py`、`git ls-files`、`cargo metadata --no-deps`、
  `pnpm ls -r --depth -1` 等不写文件的命令）。
- 禁止：创建、修改、移动、删除任何文件；安装依赖；运行会生成锁文件或构建产物的命令。

## 验证

报告中的每个项目路径都应能在仓库中找到对应清单文件；形态结论必须附依据。

## 输出格式

```markdown
## 仓库分析：<repo>

**形态**：multi-language-monorepo（依据：根目录同时有 pnpm-workspace.yaml 与 [workspace] Cargo.toml）

| 路径 | 生态 | 类型 | 清单 | 备注 |
| ---- | ---- | ---- | ---- | ---- |

**Workspace**：<生态> 根 <path>，声明成员 N 个，实际 N 个
**框架（有证据）**：…
**适用规范**：<链接列表>
**发现**：error N / warning N / info N（列出 error 与 warning）
**未确认事项**：…
**建议下一步**：<对应 Skill>
```

## 歧义与高风险

- 形态介于两类之间（如单项目附带一个独立工具目录）时，列出两种解读及各自依据，不强行归类。
- 发现密钥文件被跟踪时，只报告路径与风险，不打开或输出文件内容。
- 仓库过大导致扫描缓慢时，先报告已完成部分，再询问是否缩小范围。
