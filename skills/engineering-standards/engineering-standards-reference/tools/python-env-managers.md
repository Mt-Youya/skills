# 工具规范：Python 环境与依赖工具（uv / Poetry 等）

## 目的

让 Python 项目选用环境与锁文件工具时有统一判断标准，并保持工具可替换。

## 适用范围

Python 项目的虚拟环境、依赖解析、锁文件与命令运行。语言层规则见 [Python 规范](../languages/python/README.md)。

## 规则

### MUST

- 每个项目 MUST 只选择一个主工具管理依赖与锁文件，并在 README 写明。
- 锁文件 MUST 由所选工具生成；更换工具时 MUST 删除旧锁文件并在同一 PR 中生成新锁文件。
- CI MUST 用锁定模式安装（见下表）。

### SHOULD

- 项目元数据 SHOULD 写在标准 `[project]` 表，使其不依赖某个工具也能被构建后端识别，降低迁移成本。
- 工具私有配置 SHOULD 限定在 `[tool.<name>]` 内。
- 新项目没有既有约束时，SHOULD 在团队已采用的工具中选择；均未采用时可选 uv 或 Poetry，并记录 ADR。

### MAY

- MAY 用 `pip` + `venv` + 导出的约束文件处理极简场景。
- MAY 用 `pipx` / `uv tool` 安装全局开发工具，但项目门禁使用项目环境中的版本。

## 工具对照

| 能力           | uv                            | Poetry                                    | pip + venv                            |
| -------------- | ----------------------------- | ----------------------------------------- | ------------------------------------- |
| 锁文件         | `uv.lock`                     | `poetry.lock`                             | 无（可导出约束文件）                  |
| 锁定安装       | `uv sync --locked`            | `poetry sync`（或 `install`）+ 锁文件检查 | `pip install -r ... --require-hashes` |
| 运行命令       | `uv run <cmd>`                | `poetry run <cmd>`                        | 激活 venv 后直接运行                  |
| 多包 workspace | `[tool.uv.workspace]`         | 无原生 workspace，用 path 依赖            | 无                                    |
| Python 版本    | `.python-version`，可自动安装 | 依赖外部安装                              | 依赖外部安装                          |

具体命令以所选工具当前文档为准，表中只作对照。

## 推荐示例

README 中写明：

```markdown
本项目使用 uv 管理依赖。安装：`uv sync`；测试：`uv run pytest`。
```

## 不推荐示例

- 同一项目同时存在 `uv.lock` 和 `poetry.lock`。
- `[tool.poetry.dependencies]` 与 `[project.dependencies]` 各写一份且不一致。

## 例外

迁移期间 MAY 短暂并存两种锁文件，需 ADR 和截止日期。

## 自动检查

`repo_check.py` 检查：多种 Python 锁文件并存、存在 `pyproject.toml` 但应用缺少锁文件。

## 官方参考

核验日期：2026-12-11

- uv，Projects：<https://docs.astral.sh/uv/concepts/projects/>
- uv，Workspaces：<https://docs.astral.sh/uv/concepts/projects/workspaces/>
- Poetry，Basic usage：<https://python-poetry.org/docs/basic-usage/>
- Python 文档，venv：<https://docs.python.org/3/library/venv.html>
