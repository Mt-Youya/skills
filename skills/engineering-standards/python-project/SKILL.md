---
name: python-project
description: Creates, reviews, or adjusts Python projects and multi-package repositories using pyproject.toml (PEP 621), src layout, dependency groups (PEP 735), a single lock file from the chosen tool (uv by default, Poetry or pip-tools as alternatives), and ruff/type-check/pytest gates. Use when the user edits pyproject.toml, starts a Python package or service, asks "Python 项目结构", "uv workspace", "Poetry 还是 uv", or when repository-analyzer reports Python findings. Tool-agnostic and never forces a switch between uv, Poetry, or pip. Not for framework internals (Django/FastAPI app conventions) or notebooks-only research repos.
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# Python 项目

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。

## 何时使用

- 新建 Python 库、CLI 或服务；
- 把 `setup.py` / `requirements.txt` 项目整理为 `pyproject.toml`；
- 多个 Python 包共存（uv workspace 或多个独立项目）；
- 审查依赖分组、锁文件、测试与 lint 配置。

不适用：Django / FastAPI 等框架内部组织；仅含 notebook 的研究仓库；
在用户未决定时切换依赖管理工具。

## 执行前检查

1. 识别现有工具：`uv.lock` → uv；`poetry.lock` 或 `[tool.poetry]` → Poetry；
   `requirements*.txt` / `requirements.in` → pip / pip-tools；都没有则询问或默认 uv（新项目）。
2. 确认 Python 版本来源：`requires-python`、`.python-version`。
3. 确认布局：`src/<pkg>/` 还是平铺 `<pkg>/`；测试位置。
4. 多包时查看 `[tool.uv.workspace]` 的 `members` / `exclude` 是否与实际一致。
5. 确认本机工具可用（`uv --version` 等）；不可用时只做静态审查并说明。

## 流程

1. **项目元数据**：`[project]` 写 `name`、`version`（或动态版本）、`requires-python`、`dependencies`。
2. **布局**：新库使用 src layout；既有平铺布局不强制迁移，记录为建议。
3. **依赖分组**：开发依赖放 `[dependency-groups]`（PEP 735）或工具等价位置；可选功能放
   `[project.optional-dependencies]`。
4. **锁文件**：只保留所选工具的一个锁文件并提交（应用必须提交；库建议提交）。
5. **多包**：共享锁与版本时用 uv workspace；需要独立发布节奏时保持独立项目，各自锁文件。
6. **工具配置**：ruff、类型检查器（mypy / pyright）、pytest 配置集中在 `pyproject.toml`。
7. **运行门禁**（见“验证”）。

## 需读取的 references

- 必读：[Python 规范](../engineering-standards-reference/languages/python/README.md)、
  [Python 环境与依赖工具](../engineering-standards-reference/tools/python-env-managers.md)。
- 多包：[Workspace](../engineering-standards-reference/repository-types/workspace.md)。
- 依赖：[依赖与锁文件](../engineering-standards-reference/general/dependencies-and-lockfiles.md)。

## 修改范围

- 允许：编辑 `pyproject.toml`、新增工具配置、新增包骨架、运行所选工具的 lock / sync 使锁文件反映清单变化。
- 禁止：切换依赖管理工具；升级依赖（`uv lock --upgrade`、`poetry update`）除非用户要求；
  提交 `.venv/`；把 src layout 迁移作为顺带修改；修改 CI 中的 Python 版本矩阵而未说明。

## 验证

以 uv 为例（Poetry / pip 的等价命令见工具规范）：

```bash
uv lock --check
uv sync --locked
uv run ruff format --check .
uv run ruff check .
uv run pytest
python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>
```

项目未配置 ruff / pytest 时，报告缺失并建议，不强行引入。

## 输出格式

```markdown
## Python 检查结果

**工具**：uv / Poetry / pip-tools（依据：…）
**布局**：src / 平铺；测试位置：…
**锁文件**：<文件>（与清单一致 / 不一致）
**改动**：<文件 → 摘要>
**门禁**：lock ✅ / ruff ✅ / pytest ⚠️
**待确认**：…
```

## 歧义与高风险

- 同时存在多种锁文件或 `requirements.txt` 与 `pyproject.toml` 依赖不一致：列出差异，询问以谁为准。
- 修改 `requires-python` 会影响用户与 CI：单独确认。
- 包名、导入名、发布到 PyPI 的元数据变化：高风险，确认后再改。
