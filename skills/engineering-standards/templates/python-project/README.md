# Python 项目模板

src layout，依赖与工具配置集中在 `pyproject.toml`。

## 文件

- `pyproject.toml`：PEP 621 元数据、PEP 735 `[dependency-groups]`、构建后端、pytest 配置
- `src/app/__init__.py`：示例包
- `tests/test_app.py`：从已安装包导入的测试
- `.python-version`：Python 版本
- `.gitignore`：忽略虚拟环境、缓存与构建产物

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
uv sync
uv run ruff check .
uv run pytest
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 使用 Poetry 等其他工具时，按 [Python 环境管理工具](../../engineering-standards-reference/tools/python-env-managers.md) 替换命令与依赖组写法。
- 提交工具生成的锁文件（如 `uv.lock`）。

## 相关规范

- [Python](../../engineering-standards-reference/languages/python/README.md)
