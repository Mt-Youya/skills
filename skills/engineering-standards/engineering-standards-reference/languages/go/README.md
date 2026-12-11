# Go 规范

## 目的

为 Go Modules 项目给出模块、包边界、目录与测试的默认做法，避免照搬非官方的“标准布局”。

## 适用范围

含 `go.mod` 的项目。

## 规则

### 模块

- 每个可独立版本化的单元 MUST 有 `go.mod`；模块路径 MUST 是可获取的导入路径（如 `github.com/acme/billing`）。
- `go.mod` MUST 声明 `go` 版本；需要固定工具链时 MAY 加 `toolchain` 行。
- `go.mod` 与 `go.sum` MUST 一起提交，并保持 `go mod tidy` 后无差异。
- 一个仓库 SHOULD 只有一个模块；多模块仅用于确需独立版本化的情况。
- `go.work` SHOULD 只作为本地开发便利；若提交，CI MUST 也能在 `GOWORK=off` 下构建发布模块。

### 目录与包

- 小项目 SHOULD 从根包开始，不预建 `cmd/`、`internal/`、`pkg/`。
- 有多个可执行程序时 SHOULD 使用 `cmd/<name>/main.go`。
- 不希望被外部导入的代码 SHOULD 放 `internal/`（编译器强制的可见性边界）。
- `pkg/` 不是官方约定，MAY 使用但不推荐默认创建。
- 包名 MUST 是简短小写单词，与目录名一致，SHOULD NOT 使用 `util`、`common`、`base` 这类无意义名。
- 包之间 MUST 无循环依赖（编译器强制）；接口 SHOULD 定义在使用方。

### 测试与生成代码

- 测试 MUST 写在同目录 `*_test.go`；测试数据 SHOULD 放 `testdata/`（工具链会忽略此目录）。
- 示例 SHOULD 使用 `Example*` 函数，便于文档生成和自动验证。
- 生成代码 MUST 带标准头注释 `// Code generated ... DO NOT EDIT.`，生成命令 SHOULD 用 `//go:generate` 记录。

### 质量工具

- MUST 通过 `gofmt`（检查模式）、`go vet ./...`、`go test ./...`。
- SHOULD 运行 `govulncheck ./...`；MAY 使用 `staticcheck` 或 `golangci-lint`。

## 推荐示例

```text
billing/
├── go.mod                  # module github.com/acme/billing
├── go.sum
├── invoice.go              # package billing
├── invoice_test.go
├── cmd/billingctl/main.go
├── internal/store/store.go
└── testdata/invoice.json
```

## 不推荐示例

```text
billing/
├── pkg/utils/utils.go      # 默认创建 pkg/ 且包名无意义
├── src/                    # Go 不使用 src/ 目录
└── tests/invoice_test.go   # 测试与被测包分离，无法测试未导出标识符
```

## 例外

需要独立发布节奏的子模块（如 `api/` 作为独立客户端库）MAY 拥有自己的 `go.mod`，并在 README 说明版本策略。

## 自动检查

```bash
test -z "$(gofmt -l .)"
go vet ./...
go test ./...
go mod tidy -diff        # Go 1.23+；旧版本用 go mod tidy 后 git diff --exit-code
```

`repo_check.py` 检查：`go.mod` 与 `go.sum` 是否成对、`go.work` 中 `use` 的路径是否存在、
是否存在 `src/` 目录。

## 官方参考

核验日期：2026-12-11

- Go，Organizing a Go module：<https://go.dev/doc/modules/layout>
- Go Modules Reference：<https://go.dev/ref/mod>
- Go，Workspaces：<https://go.dev/ref/mod#workspaces>
- Effective Go，Package names：<https://go.dev/doc/effective_go#package-names>
- Go Code Review Comments：<https://go.dev/wiki/CodeReviewComments>
- cmd/go，internal 目录：<https://pkg.go.dev/cmd/go#hdr-Internal_Directories>
- govulncheck：<https://pkg.go.dev/golang.org/x/vuln/cmd/govulncheck>
