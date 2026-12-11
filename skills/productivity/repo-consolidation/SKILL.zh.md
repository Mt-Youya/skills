---
name: repo-consolidation
description: 结合离线 Rust CLI `repo-audit` 与 Google Rust Style Guide 模块化结构规范，对多包 Monorepo 与多模块代码库进行结构审计与模块化收拢。系统扫描并清理非叶子 Rust 模块承载 API 实现（`non-leaf-impl`）、违规 Rust glob 导入或跨模块嵌套 `use` 组（`rust-imports`）、模块文件与同名目录并存（`foo.rs + foo/`）、重复父目录前缀命名（`A/A-B`）、单行薄转口壳文件、跨应用/跨服务重复底座与组件、同目录平铺同前缀集群、超长文件以及退化/失效软链接。支持灵活传参（`mode`、`scope`、`checks`、`max_lines`、`max_non_leaf_lines`、`style`、`shared_target`、`parallel`、`verify`）。每当用户要求盘点可收拢项、按 Google Rust 规范做模块化重构、拆解臃肿的 `mod.rs`/`lib.rs`、规范 Rust 导入、消除跨端重复代码、拆分超长文件、抽取共享包或内核模块、治理杂乱目录命名，或从两个文件是否该合并延伸到全仓结构整理时均应触发。不用于孤立 Bug 修复、单一小功能开发或纯样式微调。
license: MIT
metadata:
  version: "1.2.0"
  language: "zh-CN"
  canonical: "SKILL.md"
  standards-baseline: "Google Rust Style Guide (https://google.github.io/styleguide/rustguide.html)"
  author: "Cyrus Doyle"
---

# 仓库结构审计与模块化收拢（Moduleful Structured）

[English canonical version](SKILL.md)。英文版为权威入口，中英文描述同一工作流，不构成独立技能。技能编写语言不覆盖用户或工作区的回复语言约定。

通过离线可组合 Rust CLI `repo-audit`（完整命令契约见 [cli/README.md](cli/README.md)）、Google Rust Style Guide 模块化组织规范（见 [rust-moduleful-guide.md](references/rust-moduleful-guide.md)）、可传参作用域控制、严格客户端/服务端与包边界隔离、分波次零冲突并行执行及全仓门禁闭环，完成跨语言仓库的**模块化结构（moduleful structured）**治理与收拢。

## 1. 先核实已安装的 `repo-audit` 命令

优先调用 `PATH` 上已安装的 `repo-audit` 单二进制，从任意仓库根目录直接运行：

```bash
command -v repo-audit && repo-audit --json doctor --root <repo-root>
```

若尚未安装或版本低于 v0.2.0（缺少 `non-leaf-impl` / `rust-imports`），从 `<skill-dir>/cli` 执行一次本地构建安装（默认装入 `~/.local/bin/repo-audit`）：

```bash
(cd <skill-dir>/cli && make install-local)
```

`repo-audit` 完全离线且无需认证（`auth.required = false`）。可选配置优先级为：CLI 参数 > `REPO_AUDIT_*` 环境变量 > `<root>/.repo-audit.toml` > `~/.repo-audit/config.toml` > 内置默认值。

## 2. 解析调用参数

同时支持 `key=value`、CLI 风格参数（`--mode execute --style moduleful`）与自然语言意图映射；动手前先简短声明本次生效的参数组合。

| 参数                 | 默认值         | 可选值                                                                                                                                                            | 作用说明                                                                                                                         |
| -------------------- | -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `mode`               | `audit`        | `audit` \| `plan` \| `execute`                                                                                                                                    | `audit` 仅输出盘点报告不改文件；`plan` 输出波次方案待确认；`execute` 落地修改并验收                                              |
| `scope`              | `.`            | 逗号分隔子路径（如 `server/,apps/web`）                                                                                                                           | 限定扫描与修改的目录范围                                                                                                         |
| `checks`             | `all`          | `all` 或以下任意组合：`module-pairs`、`prefix-repeat`、`thin-wrappers`、`cross-dup`、`prefix-clusters`、`line-limit`、`symlinks`、`non-leaf-impl`、`rust-imports` | 选择要检查或收拢的结构维度                                                                                                       |
| `max_lines`          | `500`          | 正整数，或 `0` 关闭                                                                                                                                               | 单文件行数红线；拆分目标遵循 `min(max_lines - 50, floor(max_lines * 0.9))` 留出余量                                              |
| `max_non_leaf_lines` | `20`           | 非负整数（`0` 表示非叶子模块严格只保留声明与重导出）                                                                                                              | 非叶子 Rust 模块（`non-leaf-impl`）允许的最大实现行数；默认 `20` 兼容少量胶水代码（遵循 Google Rust Style Guide）                |
| `style`              | `auto`         | `auto` \| `moduleful` \| `dir-mod` \| `inline`                                                                                                                    | `moduleful` 按 Google Rust 规范构建纯结构非叶子枢纽 + 主类型命名叶子模块 + 导入纪律；`dir-mod` 统一目录模块；`inline` 小叶子内联 |
| `shared_target`      | `auto`         | `auto` \| `existing` \| `new:<path>` \| `none`                                                                                                                    | 跨包/跨端重复代码的收拢目标：自动推断、仅复用现有共享包/内核、新建指定路径共享包或跳过抽取                                       |
| `parallel`           | `auto`         | `auto` \| `off` \| `max=<N>`                                                                                                                                      | 多独立域时是否分波次派发零重叠子代理并行执行                                                                                     |
| `verify`             | `auto`         | `auto` \| `full` \| `fast` \| `none`                                                                                                                              | 验收深度：自动探测仓库门禁（前端变动时补浏览器实测）、强制全量门禁、快速定向校验或跳过                                           |
| `exclude`            | 仓库常见忽略项 | 逗号分隔目录名                                                                                                                                                    | 额外排除的扫描目录                                                                                                               |

自然语言映射规则与常用预设见 [参数说明与常用预设](references/parameters-and-presets.md)。

**安全默认原则**：用户提出开放式审阅问题（「这俩该不该收拢」「通查一下还有哪些能收拢」）时，默认停留在 `mode=audit`；仅当用户明确要求执行或传入 `mode=execute` 时才改写文件或执行非 `--dry-run` 写入命令。

## 3. 组合使用 `repo-audit` 发现、扫描与核实候选

按「探测 → 扫描 → 精确定位 → 重复度对比 → 有界读取」的顺序组合只读命令：

```bash
# 1. 探测环境、配置与全部 Monorepo 单元
repo-audit --json doctor --root <repo-root>
repo-audit --json workspaces list --root <repo-root>

# 2. 按作用域与维度执行结构盘点（也可用 check 单跑某一项）
repo-audit --json scan --root <repo-root> --scope "<scope>" --checks "<checks>" --max-lines <max_lines> --max-non-leaf-lines <max_non_leaf_lines>
repo-audit --json check non-leaf-impl --root <repo-root> --scope "<scope>" --max-non-leaf-lines <max_non_leaf_lines>
repo-audit --json check rust-imports --root <repo-root> --scope "<scope>"

# 3. 核实候选文件，避免误判
repo-audit --json resolve <name-or-path> --root <repo-root> --scope "<scope>"
repo-audit --json diff-pair <file-a> <file-b> --root <repo-root>
repo-audit --json inspect <rel-path> --root <repo-root> --from 1 --limit 120
```

- 对 `SAME_ROLE` 跨包同名候选先跑 `diff-pair`（核对行级 Jaccard 相似度与独有行），确认存在实质重复逻辑后再决定抽包。
- 需要查看精确行切片时使用 `inspect` 作为有界只读逃生通道。
- 修复退化软链接前务必先用 `repo-audit --json fix symlinks --root <repo-root> --dry-run` 预演，确认清单后再执行真实修复。
- 阅读仓库规范（`AGENTS.md`、`CLAUDE.md`、CI workflows、工作区清单、`rustfmt.toml`、锁文件与构建/体积预算配置），确保收拢顺应现有工程约束。

## 4. 按风险与收益分四层呈现清单

1. **低风险本地卫生清理**：模块对并存（`foo.rs + foo/`）、重复父目录前缀（`A/A-B`）、失效或退化软链接、纯单行转口壳文件，以及 Rust 导入规范（`rust-imports`：跨模块嵌套 `use` 组与违规 glob 导入）。
2. **模块化结构与后端跨服务收拢**：臃肿的非叶子 Rust 模块（`non-leaf-impl`：拆出 `lib.rs` / 父 `mod.rs` 中的 API 实现到以主类型命名的叶子模块）、跨 crate/服务重复的中间件、请求边界校验器与公共底座，下沉至小而聚焦的共享内核层（库 crate 严格遵循 API 设计规范，应用 crate 优先简洁直接）。
3. **前端与 Monorepo 跨端收拢**：跨应用重复的日期/金额/HTTP/主题/遥测/SSR 代理与安全头底座、分叉的同类 UI 组件，以及业务目录内平铺的同前缀集群。
4. **超长文件职责拆分**：超过 `max_lines` 的源码与测试文件，按高内聚业务职责拆分为以主抽象命名的叶子模块。

`mode=audit` 在此处结束并给出带路径、行数、方案与权衡的清单；`mode=plan` 补充波次计划并等待确认。

## 5. 分波次零冲突执行（`mode=execute`）

在触碰共享包、SSR 框架或 Rust 多包 Workspace 之前，先阅读 [收拢模式与避坑清单](references/consolidation-patterns.md)；涉及 Rust 代码组织、模块拆分或导入整改时，同步阅读 [Google Rust Style Guide 模块化参考](references/rust-moduleful-guide.md)。

当 `parallel` 允许且存在多个互不重叠的改动域时，按严格波次组织子代理：

1. **Wave 1 — 共享底座与独立模块化拆分（并行，文件零重叠）**：后端公共中间件下沉、拆解非叶子 Rust 枢纽到按主类型命名的叶子模块、治理 Rust 导入与模块限定函数调用、共享 UI 组件提炼以及新建共享底座包源码（暂不改消费端与锁文件）。
2. **Wave 2A — 仓库中心装配（主控单线程执行）**：统一更新 `package.json` / `Cargo.toml` / `rustfmt.toml` / `tsconfig` / 测试与编译器配置 / CI `paths`，刷新 `pnpm-lock.yaml` 与 `Cargo.lock`（必要时预热 `rustup`），先跑通共享包自身检查。
3. **Wave 2B — 消费端迁移与局部收拢（并行，按 app/服务严格隔离）**：每端独立子代理接入共享包、去前缀命名、收敛子目录、清理导入并拆分该端超长文件。
4. **Wave 3 — 汇总校验、文档同步与全仓验收（主控收尾）**：用 `repo-audit --json scan --fail-on-findings` 复核清零，同步架构文档与规则说明，跑完完整门禁。

## 6. 闭环验收与准确汇报

- **结构回归门禁**：`repo-audit --json scan --root <repo-root> --scope "<scope>" --checks "<checks>" --max-lines <max_lines> --max-non-leaf-lines <max_non_leaf_lines> --fail-on-findings`。
- **静态与测试门禁**：格式化（`cargo fmt --all -- --check`）、全仓 lint（`style=moduleful` / `style=dir-mod` 的 Rust 仓库加 `cargo clippy --all-targets -- -D warnings -W clippy::self_named_module_files`）、编译器/i18n 检查、全包类型检查以及对齐 CI 环境的全量单测（`TZ=UTC`、本地测试库）。
- **构建与边界核查**：全量生产构建（`--locked`）、客户端产物禁用词与服务端符号泄漏扫描、包体积预算检查。
- **浏览器端到端实测**：改动前端 UI、路由、SSR 中间件或客户端状态且具备浏览器工具时，对生产构建产物做桌面端与移动端真实交互及 HTTP 安全头验证，验完后关闭全部临时进程并清理 `/tmp/` 文件。
- **交付汇报**：简明列出最终生效参数、各层收拢项与前后路径/行数对照、实际执行的门禁结果及未覆盖边界；未获当前轮次明确授权时，不执行 `git commit`、`git push` 或改写历史。
