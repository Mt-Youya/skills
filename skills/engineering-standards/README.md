# engineering-standards

跨项目、跨语言复用的工程规范与 Agent Skills。覆盖纯 Rust、Cargo Workspace、pnpm Monorepo、pnpm + Rust 混合 Monorepo，并为 Python、Java（Maven / Gradle）、Go、多语言 Monorepo 提供扩展规则。

## 目录

```text
skills/engineering-standards/
├── engineering-standards-reference/  # Skill：规范原文（唯一事实来源）
├── templates/               # 各形态的最小骨架
├── repository-analyzer/     # Skill：只读识别仓库形态
├── repository-structure/    # Skill：设计目录结构与迁移计划
├── rust-workspace/          # Skill：Rust 与 Cargo Workspace
├── pnpm-monorepo/           # Skill：pnpm 与 JS/TS
├── python-project/          # Skill：Python（uv / Poetry 可替换）
├── java-project/            # Skill：Maven / Gradle
├── go-project/              # Skill：Go 模块与 go.work
└── engineering-governance/  # Skill：只读检查脚本、CI 门禁、例外与 ADR
```

规则只写在 [engineering-standards-reference/](engineering-standards-reference/SKILL.md) 中。其他 Skill 按需读取对应规范，不复制规则正文。

## Skills

| Skill                                                                       | 何时使用                                                          | 是否修改文件                              |
| --------------------------------------------------------------------------- | ----------------------------------------------------------------- | ----------------------------------------- |
| [repository-analyzer](repository-analyzer/SKILL.md)                         | 识别语言、构建工具、workspace 与仓库形态，判断适用哪些规范        | 否                                        |
| [repository-structure](repository-structure/SKILL.md)                       | 设计或评估目录结构，决定新项目放在哪里，拆分或合并仓库            | 只在用户批准书面计划后移动文件            |
| [rust-workspace](rust-workspace/SKILL.md)                                   | 编辑 `Cargo.toml`、新增 crate、把单 crate 改成 workspace          | 是，限 Rust 清单与代码                    |
| [pnpm-monorepo](pnpm-monorepo/SKILL.md)                                     | 编辑 `pnpm-workspace.yaml` / `package.json`、新增包、统一依赖版本 | 是，限 JS 清单与配置                      |
| [python-project](python-project/SKILL.md)                                   | 编辑 `pyproject.toml`、新建包或服务、选择环境管理工具             | 是，限 Python 清单与配置                  |
| [java-project](java-project/SKILL.md)                                       | 编辑 `pom.xml` / `build.gradle(.kts)`、新增模块、集中管理版本     | 是，限构建脚本                            |
| [go-project](go-project/SKILL.md)                                           | 编辑 `go.mod` / `go.work`、新增命令或包、拆分模块                 | 是，限 Go 模块文件与代码                  |
| [engineering-governance](engineering-governance/SKILL.md)                   | 按规范检查仓库、接入 CI 门禁、处理发现项与例外                    | 脚本只读；只在用户同意后写 ADR 或 CI 配置 |
| [engineering-standards-reference](engineering-standards-reference/SKILL.md) | 查阅规则原文；其他 Skill 的规范来源，安装时一并选上               | 否                                        |

典型顺序：先用 repository-analyzer 识别形态，再按形态选语言 Skill 或 repository-structure，最后用 engineering-governance 检查并接入 CI。

## 安装

```sh
npx skills add Mt-Youya/skills --skill engineering-standards-reference --skill repository-analyzer --skill engineering-governance
```

规范本身是一个 Skill：`engineering-standards-reference`。其他 Skill 通过同级相对路径
`../engineering-standards-reference/` 读取规则，所以安装任何一个 Skill 时都应一并安装它。

skills CLI 没有技能依赖机制，无法强制安装。因此每个 Skill 开始前会先检查
`../engineering-standards-reference/SKILL.md` 是否存在：缺失时提示用户并给出安装命令，
**用户同意后才安装，不会静默安装**；用户拒绝或离线时，改读 GitHub 上的
[规范原文](https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference)（main 分支最新版，可能与已装版本不一致）。
`templates/` 不是 Skill，不随安装复制，需要时从仓库获取。

## 检查脚本

[`repo_check.py`](engineering-governance/scripts/repo_check.py) 只依赖 Python 3.11+ 标准库，只读运行，不移动、删除、重命名或修改任何文件。

```sh
python3 skills/engineering-standards/engineering-governance/scripts/repo_check.py <repo-root>
python3 skills/engineering-standards/engineering-governance/scripts/repo_check.py <repo-root> --format json
python3 skills/engineering-standards/engineering-governance/scripts/repo_check.py <repo-root> --fail-on error
```

检查本仓库时加 `--exclude 'skills/engineering-standards/templates'`，因为模板骨架故意不含锁文件和 Wrapper。

退出码：0 表示通过，1 表示存在达到 `--fail-on` 级别的发现，2 表示参数或运行错误。发现代码见 [finding-codes.md](engineering-governance/references/finding-codes.md)，CI 接入见 [ci-integration.md](engineering-governance/references/ci-integration.md)。

运行测试：

```sh
cd skills/engineering-standards/engineering-governance/scripts
python3 -m unittest test_repo_check.py
```

## 首版范围

首版不提供全部框架规范，不强制微服务、Clean Architecture 或 Monorepo，不自动迁移目录，不自动修改依赖版本或锁文件。偏离规范时按 [例外与 ADR](engineering-standards-reference/general/exceptions-and-adr.md) 记录。
