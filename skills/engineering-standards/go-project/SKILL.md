---
name: go-project
description: Creates, reviews, or adjusts Go modules and multi-module repositories — go.mod/go.sum, module paths, cmd/ and internal/ layout, go.work for local multi-module development, toolchain directives, and gofmt/go vet/go test gates. Use when the user edits go.mod or go.work, adds a command or package, splits a module, asks "Go 项目目录怎么放", "go.work 要不要提交", or when repository-analyzer reports Go findings. Does not impose pkg/ or framework layouts. Not for changing module paths of published modules without approval.
license: MIT
metadata:
  version: "0.1.0"
  language: "zh-CN"
  author: "Cyrus Doyle"
  suite: "engineering-standards"
---

# Go 项目

## 规范位置

规范位于同级 Skill `engineering-standards-reference`（路径 `../engineering-standards-reference/`）。开始前先确认 `../engineering-standards-reference/SKILL.md` 是否存在：

- 存在：直接按需读取。
- 缺失：告诉用户缺少该 Skill，并给出安装命令（与本 Skill 装在同一个 Agent 和范围，必要时加 `-a <agent>` 或 `-g`）：
  `npx skills add Mt-Youya/skills --skill engineering-standards-reference`。**用户同意后才执行，不要静默安装。**
  用户拒绝或无法联网时，改读 <https://github.com/Mt-Youya/skills/tree/main/skills/engineering-standards/engineering-standards-reference>，并说明此次规范来自线上 main 分支，可能与已装版本不一致。

## 何时使用

- 新建 Go 模块（库、CLI、服务）；
- 新增命令（`cmd/<name>`）或内部包（`internal/`）；
- 仓库内有多个 Go 模块，需要 `go.work` 或决定是否拆分模块；
- 审查 `go.mod`、`go.sum`、目录布局与门禁。

不适用：已发布模块的路径变更（需确认）；Web 框架内部约定；生成代码工具链（protobuf 等）的细节。

## 执行前检查

1. `go version`；读取 `go.mod` 的 `go` 与 `toolchain` 指令。本机无 Go 时只做静态审查并说明。
2. 列出所有 `go.mod`（跳过 `vendor/`、`testdata/`），确认每个都有对应 `go.sum`（无依赖时可缺）。
3. 存在 `go.work` 时，对照 `use` 指令与实际模块。
4. 确认模块路径与仓库托管地址是否一致。

## 流程

1. **模块划分**：默认一个仓库一个模块；只有需要独立版本发布时才拆分多模块。
2. **布局**：可执行入口放 `cmd/<name>/main.go`；不对外暴露的包放 `internal/`；
   单一命令的小项目可直接在根放 `main.go`。不强制 `pkg/`（非官方约定）。
3. **go.work**：用于本地联调多个模块；是否提交由团队决定并记录（库仓库通常不提交）。
4. **依赖**：修改依赖后运行 `go mod tidy`；提交 `go.mod` 与 `go.sum`。
5. **运行门禁**（见“验证”）。

## 需读取的 references

- 必读：[Go 规范](../engineering-standards-reference/languages/go/README.md)。
- 多模块：[Workspace](../engineering-standards-reference/repository-types/workspace.md)。

## 修改范围

- 允许：编辑 `go.mod`（因新增导入而变化）、运行 `go mod tidy`、新增 `cmd/` 与 `internal/` 下的包、
  新增或调整 `go.work`（经用户同意）。
- 禁止：`go get -u` 升级依赖（除非用户要求）；修改模块路径；提交 `vendor/` 的变化而未说明；
  删除模块。

## 验证

```bash
gofmt -l .
go vet ./...
go test ./...
go mod tidy -diff
python3 <skill-dir>/../engineering-governance/scripts/repo_check.py <root>
```

`gofmt -l` 有输出即为未格式化文件。多模块时在每个模块目录分别运行，或在 `go.work` 下运行。
`go mod tidy -diff` 需要 Go 1.23+；旧版本改为运行 `go mod tidy` 后检查 `git diff`。

## 输出格式

```markdown
## Go 检查结果

**模块**：<路径>（go 1.xx，toolchain …）
**布局**：cmd/ N 个命令，internal/ 有 / 无
**go.work**：无 / 有（use N，提交 / 未提交）
**改动**：…
**门禁**：gofmt ✅ / vet ✅ / test ⚠️
**待确认**：…
```

## 歧义与高风险

- 模块路径与托管地址不一致：报告，不修改（会破坏导入）。
- 拆分或合并模块会改变导入路径与版本发布：交给 `repository-structure` 出计划并确认。
- 提升 `go` 指令版本会要求所有使用者升级：单独确认。
