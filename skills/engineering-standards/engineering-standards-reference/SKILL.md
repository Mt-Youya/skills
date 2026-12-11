---
name: engineering-standards-reference
description: The single source of truth for the engineering-standards rule set — general rules, repository shapes, Rust, TypeScript/JavaScript, Python, Java, Go, Spring Boot, pnpm, and Python environment managers. Use when the user asks what a rule says, where a rule lives, or which standards apply to a project, or says "查规范", "规范原文", "这条规则怎么写的". Also install it together with any other skill in the engineering-standards suite, because those skills read their rules from this skill's directory. Read-only; it changes nothing.
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# 工程规范（规则原文）

本 Skill 是全部规则的唯一事实来源。同套的其他 Skill（`repository-analyzer`、`repository-structure`、
`rust-workspace`、`pnpm-monorepo`、`python-project`、`java-project`、`go-project`、
`engineering-governance`）只引用这里的规则，不另写一份。

## 何时使用

- 用户要查阅某条规则的原文、适用范围、级别（MUST / SHOULD / MAY）或官方依据；
- 安装同套的其他 Skill 时一并安装本 Skill，否则那些 Skill 里指向规范的链接会失效。

本 Skill 只读。修改仓库结构用 `repository-structure`，修改清单用对应语言 Skill，
按规范检查仓库用 `engineering-governance`。

## 目录

| 层       | 目录                                           | 内容                                   |
| -------- | ---------------------------------------------- | -------------------------------------- |
| 索引     | [README.md](README.md)                         | 按项目类型快速查找                     |
| 通用     | [general/](general/README.md)                  | 与语言无关的工程规则、规则级别、优先级 |
| 仓库形态 | [repository-types/](repository-types/README.md) | 单项目、Monorepo、Workspace、多语言    |
| 语言     | [languages/](languages/README.md)              | Rust、TS/JS、Python、Java、Go          |
| 框架     | [frameworks/](frameworks/README.md)            | 仅对使用该框架的项目生效               |
| 工具     | [tools/](tools/README.md)                      | 可替换的工具（pnpm、uv/Poetry 等）     |

规则冲突时的优先级与 MUST / SHOULD / MAY 定义见 [general/README.md](general/README.md)。
偏离规范时按 [exceptions-and-adr.md](general/exceptions-and-adr.md) 记录。

## 安装

```sh
npx skills add Mt-Youya/skills --skill engineering-standards-reference
```

单独安装本 Skill 即可离线查阅规范。与同套其他 Skill 一起安装时，
它们通过同级目录 `../engineering-standards-reference/` 读取规则。
