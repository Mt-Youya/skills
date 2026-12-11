# Monorepo

## 目的

在一个仓库中管理多个项目时，明确根目录与成员的职责、应用与可复用包的边界、任务入口。

## 适用范围

包含两个及以上可独立构建单元的仓库，不论语言。多语言的额外规则见
[multi-language-monorepo.md](multi-language-monorepo.md)。

## 规则

### MUST

- 每个成员 MUST 是自洽项目：有自己的清单、能用原生命令单独构建和测试。
- 根目录 MUST NOT 放产品源码；根只负责：工作区声明、共享工具配置、CI、文档、任务入口。
- 成员间依赖 MUST 通过包管理器声明（workspace 依赖、path 依赖、项目引用），
  MUST NOT 通过相对路径直接 import 另一成员的内部文件。
- 依赖方向 MUST 无环；可复用包 MUST NOT 依赖应用。

### SHOULD

- 成员 SHOULD 按角色分目录，并在根 README 说明。常见约定：

  | 目录        | 角色                               |
  | ----------- | ---------------------------------- |
  | `apps/`     | 可部署 / 可运行的应用、服务、CLI   |
  | `packages/` | JS/TS 可复用包                     |
  | `crates/`   | Rust 可复用 crate                  |
  | `services/` | 后端服务（团队习惯时替代 `apps/`） |
  | `tools/`    | 内部开发工具                       |

  名字可按生态调整，但同一仓库内 MUST 一致。

- 共享配置（lint、格式化、tsconfig 基础配置）SHOULD 放根目录或专门的配置包，成员继承而非复制。
- 根级任务入口（Makefile、justfile、根 `package.json` scripts）SHOULD 只编排原生命令，
  任何任务都 SHOULD 能绕过入口直接用原生工具执行。
- CI SHOULD 按变更路径运行受影响成员（见 [../general/ci-quality-gates.md](../general/ci-quality-gates.md)）。
- 可复用包 SHOULD 有明确的公开入口（导出清单、`lib.rs`、`__init__.py`、Java module），
  其他成员只依赖公开入口。

### MAY

- MAY 引入构建编排工具（Turborepo、Nx、Bazel 等），但须先证明原生 workspace 命令不够用，
  并在 ADR 中记录。
- MAY 使用 `CODEOWNERS` 按目录分配评审。

## 推荐示例

```text
repo/
├── README.md            # 列出成员及职责
├── apps/web/            # 依赖 packages/ui
├── apps/api/
├── packages/ui/
└── packages/config/     # 共享 eslint/tsconfig
```

## 不推荐示例

```text
repo/
├── src/                     # 根目录还放着产品源码
├── apps/web/src/index.ts    # import "../../api/src/db"   跨成员引用内部文件
└── packages/shared/         # 依赖 apps/api               依赖方向反了
```

## 例外

从多仓库迁入的历史成员可暂时保留原结构，在 README 标记并安排收敛。

## 自动检查

`repo_check.py` 检查：根目录与成员清单是否并存于同一生态时根目录有源码、
workspace 声明与实际成员是否一致（见 [workspace.md](workspace.md)）。依赖方向需人工或生态工具检查。

## 官方参考

核验日期：2026-12-11

- pnpm，Workspace：<https://pnpm.io/workspaces>
- Cargo，Workspaces：<https://doc.rust-lang.org/cargo/reference/workspaces.html>
- monorepo.tools（概念对比）：<https://monorepo.tools/>
