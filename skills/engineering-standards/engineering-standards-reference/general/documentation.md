# README 与文档规范

## 目的

保证新成员和 Agent 能在几分钟内知道项目做什么、怎么跑、规则和决策记录在哪。

## 适用范围

仓库根目录与每个可独立发布或运行的成员项目。

## 规则

### MUST

- 根 `README.md` MUST 包含：一句话用途、前置工具与版本、安装 / 构建 / 测试命令。
- README 中的命令 MUST 与仓库实际文件一致（脚本名、路径、工具版本）。
- 对外发布的项目 MUST 有许可证文件（见 [security-and-licensing.md](security-and-licensing.md)）。
- 影响多人或长期难以回退的技术决策 MUST 记录为 ADR（见 [exceptions-and-adr.md](exceptions-and-adr.md)）。

### SHOULD

- Monorepo 根 README SHOULD 列出成员目录及其职责，或链接到索引。
- 每个可独立发布 / 部署的成员 SHOULD 有自己的 README，说明边界和本地命令。
- 接受外部贡献的仓库 SHOULD 提供 `CONTRIBUTING.md`（开发环境、门禁命令、提交约定）。
- 发布版本的项目 SHOULD 维护 `CHANGELOG.md` 或等价的发布说明机制。
- 同一条规则 SHOULD 只在一处定义，其他文档链接过去，不复制。
- 长文档 SHOULD 放在 `docs/`，ADR 放在 `docs/adr/`。

### MAY

- MAY 提供英文与其他语言的 README，但需注明哪一份为准，并同步更新。
- MAY 使用 `AGENTS.md` / `CLAUDE.md` 等文件给 Agent 提供仓库约定；内容应链接到规范，
  不应另写一套规则。

## 推荐示例

```markdown
# acme-billing

计费服务：接收用量事件并生成账单。

## 前置

- Rust 1.85+（见 rust-toolchain.toml）

## 开发

cargo build
cargo test --workspace

## 文档

- 架构决策：docs/adr/
```

## 不推荐示例

- README 只有项目名，或仍是脚手架生成的默认内容。
- README 写 `npm run build`，实际仓库使用 pnpm 且无此脚本。
- 同一条代码规范在 README、CONTRIBUTING、AGENTS.md 中各写一遍，措辞不同。

## 例外

内部一次性实验仓库 MAY 只写一段 README，但仍需构建命令。

## 自动检查

`repo_check.py` 检查根 README 是否存在、是否过短、是否提到构建或测试命令；
Monorepo 成员缺少 README 时报 `info`。

## 官方参考

核验日期：2026-12-11

- GitHub Docs，About READMEs：<https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes>
- Keep a Changelog：<https://keepachangelog.com/>
- ADR 资料汇总：<https://adr.github.io/>
