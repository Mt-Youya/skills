# Cargo workspace 模板

虚拟清单 workspace，适合多个 crate。

## 文件

- `Cargo.toml`：虚拟清单：`resolver = "3"`、`[workspace.package]`、`[workspace.dependencies]`、`[workspace.lints]`
- `crates/core/Cargo.toml`：成员 crate，继承 workspace 字段与 lints
- `crates/core/src/lib.rs`：示例库与测试
- `.gitignore`：忽略 `/target/` 与 `.env`

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- `Cargo.lock`、`[profile]`、`[patch]` 只放在根目录。
- 新增 crate 放到 `crates/<name>/`，`members` 的 glob 会自动包含。

## 相关规范

- [Rust](../../engineering-standards-reference/languages/rust/README.md)
- [Workspace](../../engineering-standards-reference/repository-types/workspace.md)
