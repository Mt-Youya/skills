# Go 模块模板

单模块，可执行入口在 `cmd/`，内部实现在 `internal/`。

## 文件

- `go.mod`：模块路径与 Go 版本
- `cmd/app/main.go`：入口
- `internal/greet/`：内部包与测试
- `.gitignore`：忽略 `/bin/` 与 `.env`

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
gofmt -l .
go vet ./...
go test ./...
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 有依赖后运行 `go mod tidy` 并提交 `go.sum`。
- 只有一个小程序时可以把 `main.go` 放在根目录。
- 多模块联调用 `go.work`，是否提交由团队决定并写进 ADR。

## 相关规范

- [Go](../../engineering-standards-reference/languages/go/README.md)
