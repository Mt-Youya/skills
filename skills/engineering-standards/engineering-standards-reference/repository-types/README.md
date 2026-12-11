# 仓库形态规范

仓库形态描述“一个仓库里有几个项目、怎么组织”，与编程语言无关。Monorepo 是组织方式，不是语言。

| 文档                                                     | 适用情形                                             |
| -------------------------------------------------------- | ---------------------------------------------------- |
| [single-project.md](single-project.md)                   | 仓库只有一个可构建项目                               |
| [monorepo.md](monorepo.md)                               | 一个仓库包含多个项目（同一语言或多语言都适用）       |
| [workspace.md](workspace.md)                             | 使用包管理器 workspace 机制，以及多套 workspace 共存 |
| [multi-language-monorepo.md](multi-language-monorepo.md) | 多种语言 / 构建系统并存的仓库                        |

## 如何选择

1. 只有一个可独立构建、发布或部署的单元 → 单项目仓库。不要为了“将来可能”预建 monorepo 目录。
2. 多个单元需要原子化地一起修改（共享类型、协议、发布节奏）→ Monorepo。
3. 多个单元生命周期、团队、权限完全独立 → 分开仓库通常更简单。
4. Monorepo 内同一语言有多个包 → 使用该语言的 workspace 机制。
5. 存在多种语言 → 每种语言各自的 workspace 只管自己的成员，再遵守多语言规则。

形态判断可用 [`repository-analyzer`](../../repository-analyzer/SKILL.md) 或
`engineering-governance/scripts/repo_check.py --format json` 获得。
