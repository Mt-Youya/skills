# 命名规范

## 目的

让名字可预测：看到目录名能猜到内容，看到包名能找到目录。

## 适用范围

目录、文件、包 / 模块名、分支名、环境变量。代码标识符（变量、类型、函数）的大小写风格
以语言官方风格为准，见各语言规范。

## 规则

### MUST

- 同一仓库内同类事物 MUST 使用同一种命名风格。
- 包名 / 模块名 MUST 符合其生态的合法字符规则（如 Rust crate、npm 包、Python 分发名、
  Java 包名、Go 模块路径各自的约束）。
- 环境变量 MUST 使用 `UPPER_SNAKE_CASE`。
- 文件名 MUST NOT 依赖大小写区分（`Readme.md` 与 `README.md` 不能并存），以免在大小写
  不敏感的文件系统上冲突。

### SHOULD

- 语言无特定惯例时，目录和非代码文件 SHOULD 使用小写 `kebab-case`。
- 语言有惯例时 SHOULD 跟随语言：Python 模块和 Rust 源文件用 `snake_case`，
  Java 源文件名与公开类名一致，Go 包名用简短小写单词。
- 成员目录名 SHOULD 与其包名一致或可直接推出（`packages/ui` ↔ `@acme/ui`，
  `crates/acme-core` ↔ `acme-core`）。
- 名字 SHOULD 表达职责而非技术形态：`billing` 优于 `utils2`、`common-new`。
- 目录内的文件名 SHOULD NOT 重复目录前缀（`auth/auth-service.ts` 可改为 `auth/service.ts`），
  除非语言工具链要求（如 Java 类名）。

### MAY

- npm 包 MAY 使用组织作用域（`@acme/*`）避免与公共包重名。
- 分支名 MAY 采用 `<type>/<short-topic>`，如 `feat/login-rate-limit`（见 [git-workflow.md](git-workflow.md)）。

## 推荐示例

```text
packages/http-client/      → @acme/http-client
crates/acme-storage/       → acme-storage
src/acme_cli/              → Python import 名 acme_cli，分发名 acme-cli
```

## 不推荐示例

```text
packages/HttpClient/       → @acme/http-client-v2   # 目录名与包名无法互推
src/common/ src/utils/ src/helpers/                 # 同义杂项目录并存
```

## 例外

外部约束要求的名字（生成代码目录、平台强制文件名、公开 API 已发布的包名）保留原样，
在 README 或 ADR 中注明原因。

## 自动检查

`repo_check.py` 检查大小写冲突的文件名。其余规则依赖评审。

## 官方参考

核验日期：2026-12-11

- Cargo，package.name：<https://doc.rust-lang.org/cargo/reference/manifest.html#the-name-field>
- npm，package.json name：<https://docs.npmjs.com/cli/configuring-npm/package-json#name>
- Python Packaging，名称规范化：<https://packaging.python.org/en/latest/specifications/name-normalization/>
- Go，Module paths：<https://go.dev/ref/mod#module-path>
