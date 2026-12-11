# pnpm + Rust 混合 monorepo 模板

JS 应用与 Rust crate 共存，各用自己的 workspace。

## 文件

- `package.json`：pnpm 根清单
- `pnpm-workspace.yaml`：只匹配 `apps/*`
- `apps/web/`：示例 JS 应用
- `Cargo.toml`：Cargo 虚拟清单，只管理 `crates/*`
- `crates/core/`：示例 crate
- `.node-version`：Node 版本
- `.gitignore`：同时忽略 JS 与 Rust 构建产物

## 使用

1. 把本目录内容（不含本 README）复制到新仓库根目录。
2. 按实际项目替换示例名称（`app`、`acme`、`com.example`、`example.com/app` 等）。
3. 写项目自己的 README.md，说明用途、安装、构建与测试命令。
4. 运行下方验证命令；首次安装后提交生成的锁文件。

## 验证

```bash
pnpm install
pnpm test
cargo test --workspace
python3 ../../engineering-governance/scripts/repo_check.py .
```

## 说明

- 两个 workspace 的成员目录互不重叠，pnpm glob 不要用 `**`。
- `pnpm-lock.yaml` 与 `Cargo.lock` 都放在根目录并分别提交。
- Rust 产物供 JS 调用（如 napi、wasm）时，绑定方式写进 ADR。

## 相关规范

- [多语言 Monorepo](../../engineering-standards-reference/repository-types/multi-language-monorepo.md)
- [pnpm](../../engineering-standards-reference/tools/pnpm.md)
- [Rust](../../engineering-standards-reference/languages/rust/README.md)
