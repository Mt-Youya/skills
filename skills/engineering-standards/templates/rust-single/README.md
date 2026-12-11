# 单 crate 模板

最小 Rust 二进制项目，不使用 workspace。

## 文件

- `Cargo.toml`：包清单，edition 2024
- `src/main.rs`：入口与一个单元测试
- `.gitignore`：忽略 `/target/` 与 `.env`

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 二进制项目提交 `Cargo.lock`。
- 库项目把 `src/main.rs` 换成 `src/lib.rs`。
- 出现第二个 crate 时再改用 rust-workspace 模板。

## 相关规范

- [Rust](../../engineering-standards-reference/languages/rust/README.md)
- [单项目仓库](../../engineering-standards-reference/repository-types/single-project.md)
