# CI 接入示例

把 `repo_check.py` 作为合并门禁。脚本只读、无第三方依赖，任何有 Python 3.11+ 的 Runner 都可运行。

## 原则

1. 先以 `--fail-on error` 上线；稳定且团队同意后再提升到 `warning`。
2. 多语言仓库用路径过滤，只在规范或清单变化时运行。
3. 检查失败应给出可读输出：CI 同时保留文本输出（日志）与 JSON（产物，便于后续分析）。

## GitHub Actions

```yaml
name: repo-structure
on:
  pull_request:
    paths:
      - "**/Cargo.toml"
      - "**/package.json"
      - "**/pnpm-workspace.yaml"
      - "**/pyproject.toml"
      - "**/pom.xml"
      - "**/*.gradle*"
      - "**/go.mod"
      - "**/go.work"
      - "skills/engineering-standards/**"

jobs:
  check:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-python@v5
        with:
          python-version: "3.12"
      - name: 仓库结构检查
        run: |
          python3 skills/engineering-standards/engineering-governance/scripts/repo_check.py . --fail-on error
```

## GitLab CI

```yaml
repo-structure:
  image: python:3.12
  rules:
    - changes: ["**/Cargo.toml", "**/package.json", "**/pyproject.toml", "**/go.mod"]
  script:
    - python3 skills/engineering-standards/engineering-governance/scripts/repo_check.py . --fail-on error
```

## 本地预提交

```bash
python3 skills/engineering-standards/engineering-governance/scripts/repo_check.py . --fail-on error
```

可放入 pre-commit 框架的 `local` hook，`language: system`，`pass_filenames: false`。

## 说明

- 路径按仓库实际位置调整；规范以 git submodule 或子目录引入时改为对应路径。
- 需要排除示例目录时在命令中加 `--exclude 'examples/*'`。
  本仓库的模板骨架不是独立项目，检查本仓库时加 `--exclude 'skills/engineering-standards/templates'`。
- JSON 输出用于归档：`repo_check.py . --format json > repo-check.json`。
