# 仓库目录结构

## 目的

让人和 Agent 在不读代码的情况下，能从根目录判断项目是什么、怎么构建、规则在哪。

## 适用范围

所有仓库。语言内部的源码布局见 [`../languages/`](../languages/)；多项目仓库的成员组织见
[`../repository-types/`](../repository-types/)。

## 规则

### MUST

- 根目录 MUST 有 `README.md`，说明用途、构建与测试命令（见 [documentation.md](documentation.md)）。
- 根目录 MUST 有版本控制忽略文件（如 `.gitignore`），覆盖构建产物、依赖缓存和本地密钥文件。
- 构建产物（`target/`、`dist/`、`build/`、`node_modules/`、`.venv/` 等）MUST NOT 提交。
- 每个可独立构建的项目 MUST 有自己的语言原生清单文件（`Cargo.toml`、`package.json`、
  `pyproject.toml`、`pom.xml`、`build.gradle(.kts)`、`go.mod`），且位于该项目根目录。
- 仓库 MUST NOT 依赖绝对路径或个人机器路径才能构建。

### SHOULD

- 根目录 SHOULD 只保留入口性文件：README、许可证、清单、工具链版本、CI 与编辑器配置、
  顶层目录。零散脚本放到 `scripts/`，文档放到 `docs/`。
- 工具链版本 SHOULD 固定在仓库内（如 `rust-toolchain.toml`、`.node-version`、
  `.python-version`、`packageManager` 字段、Maven/Gradle Wrapper）。
- 通用目录名 SHOULD 采用下表的语义；同一含义不要并存两个名字（如 `doc/` 与 `docs/`）。

| 目录          | 语义                                  |
| ------------- | ------------------------------------- |
| `docs/`       | 面向人的长文档、设计说明、`docs/adr/` |
| `scripts/`    | 开发、发布、维护脚本（非产品代码）    |
| `examples/`   | 可运行的使用示例                      |
| `tests/`      | 语言惯例允许时的集成 / 端到端测试     |
| `tools/`      | 仓库内部开发工具（可含独立清单）      |
| `.github/` 等 | CI 平台配置                           |

### MAY

- MAY 用 `Makefile`、`justfile` 或根 `package.json` scripts 提供统一任务入口，但它们只能
  调用原生命令，不替代原生命令（见 [../repository-types/monorepo.md](../repository-types/monorepo.md)）。
- 只有一个项目时 MAY 把源码直接放在根目录，不必为了“统一”新增 `apps/`、`packages/`。

## 推荐示例

```text
my-service/
├── README.md
├── LICENSE
├── .gitignore
├── Cargo.toml          # 或 package.json / pyproject.toml / go.mod ...
├── src/
├── tests/
└── docs/adr/
```

## 不推荐示例

```text
my-service/
├── README.md
├── test.sh  deploy-old.sh  notes.txt   # 零散脚本堆在根目录
├── doc/  docs/                         # 同义目录并存
├── dist/                               # 构建产物已提交
└── packages/                           # 只有一个项目却预建空的 monorepo 目录
```

## 例外

历史仓库已有不同目录名时，以一致为先：在 README 中说明映射关系即可，不要求迁移。
迁移需走 [`repository-structure`](../../repository-structure/SKILL.md) 的计划与确认流程。

## 自动检查

`engineering-governance/scripts/repo_check.py` 检查：README 与忽略文件是否存在、
已跟踪的常见构建产物目录、同义目录并存。

## 官方参考

核验日期：2026-12-11

- GitHub Docs，About READMEs：<https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes>
- Git 文档，gitignore：<https://git-scm.com/docs/gitignore>
