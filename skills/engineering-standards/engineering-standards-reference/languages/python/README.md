# Python 规范

## 目的

为 Python 应用、库与多包仓库给出以 `pyproject.toml` 为核心、工具可替换的默认做法。

## 适用范围

含 `pyproject.toml`（或遗留 `setup.py` / `setup.cfg` / `requirements*.txt`）的项目。
环境与锁文件工具（uv、Poetry 等）的差异见 [工具规范：Python 环境与依赖工具](../../tools/python-env-managers.md)。
Web 框架（Django、FastAPI 等）的目录约定属于框架层。

## 规则

### 项目元数据

- 新项目 MUST 用 `pyproject.toml` 作为唯一元数据来源，MUST 声明 `[build-system]`。
- 项目元数据 SHOULD 写在标准 `[project]` 表（PEP 621），而不是工具私有表；
  工具配置写在 `[tool.<name>]`。
- MUST 声明 `requires-python`。
- 分发名 SHOULD 使用 `kebab-case`，import 包名使用 `snake_case`，两者可互推。

### 布局

| 形态        | 推荐布局                                                 |
| ----------- | -------------------------------------------------------- |
| 单模块脚本  | 根目录一个 `.py` 加 `pyproject.toml`（MAY）              |
| 可安装的库  | **src layout**：`src/<import_name>/`                     |
| 应用 / 服务 | src layout（SHOULD）；已有 flat layout 的项目 MAY 保持   |
| 多包仓库    | 每包独立 `pyproject.toml`，用 workspace 或 path 依赖连接 |

- 可发布的库 SHOULD 使用 src layout，避免测试意外导入未安装的工作目录代码。
- 测试 SHOULD 放 `tests/`，共享 fixtures 放 `tests/conftest.py`，测试数据放 `tests/data/` 或就近目录。
- 可执行入口 SHOULD 通过 `[project.scripts]` 声明，而不是要求用户运行 `python path/to/file.py`。

### 环境与依赖

- 虚拟环境 MUST NOT 提交（`.venv/` 被忽略）。
- 应用 MUST 提交锁文件（由所选工具生成，如 `uv.lock`、`poetry.lock`），CI 按锁文件安装。
- 库的 `[project.dependencies]` SHOULD 使用宽松下界，不固定精确版本；精确版本由锁文件负责。
- 开发依赖 SHOULD 用 `[dependency-groups]`（PEP 735）或所选工具的等价机制，不混入运行时依赖。
- `requirements.txt` MAY 作为导出产物（部署平台需要时），但 MUST NOT 与 `pyproject.toml` 双向手工维护。

### 质量工具

- MUST 有格式化与 Lint（如 Ruff，或 Black + Flake8 等），CI 以检查模式运行。
- 库与中大型应用 SHOULD 运行类型检查（mypy、Pyright 等），配置写在 `pyproject.toml`。
- 测试 SHOULD 使用 pytest；默认测试不访问网络。

## 推荐示例

```toml
[project]
name = "acme-billing"
version = "0.1.0"
requires-python = ">=3.12"
dependencies = ["httpx>=0.27"]

[project.scripts]
acme-billing = "acme_billing.cli:main"

[dependency-groups]
dev = ["pytest>=8", "ruff>=0.6"]

[build-system]
requires = ["hatchling"]
build-backend = "hatchling.build"

[tool.ruff]
line-length = 100
```

```text
acme-billing/
├── pyproject.toml
├── uv.lock
├── src/acme_billing/__init__.py
└── tests/test_invoice.py
```

## 不推荐示例

- 同时维护 `setup.py`、`setup.cfg`、`pyproject.toml` 三处元数据。
- `requirements.txt` 和 `requirements-dev.txt` 手写精确版本，同时 `pyproject.toml` 又写一份范围。
- 提交 `.venv/` 或 `__pycache__/`。
- 测试通过修改 `sys.path` 导入源码。

## 例外

遗留项目 MAY 保留 `setup.py`，但新增元数据写入 `pyproject.toml` 并在 ADR 中给出迁移计划。

## 自动检查

示例（uv；Poetry 等价命令见工具规范）：

```bash
uv sync --locked
uv run ruff format --check .
uv run ruff check .
uv run pytest
```

`repo_check.py` 检查：`pyproject.toml` 是否有 `[project]` 与 `[build-system]`、`requires-python`、
锁文件存在性、`.venv` 是否被跟踪、uv workspace 成员一致性。

## 官方参考

核验日期：2026-12-11

- Python Packaging User Guide，Writing pyproject.toml：<https://packaging.python.org/en/latest/guides/writing-pyproject-toml/>
- Python Packaging，src layout vs flat layout：<https://packaging.python.org/en/latest/discussions/src-layout-vs-flat-layout/>
- PEP 621：<https://peps.python.org/pep-0621/>
- PEP 735（dependency groups）：<https://peps.python.org/pep-0735/>
- pytest，Good Integration Practices：<https://docs.pytest.org/en/stable/explanation/goodpractices.html>
- Ruff：<https://docs.astral.sh/ruff/>
