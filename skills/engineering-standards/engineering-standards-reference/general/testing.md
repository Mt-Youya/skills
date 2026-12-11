# 测试组织规范

## 目的

让测试可发现、可在本地与 CI 用同一条命令运行，并清楚区分各层测试的成本和职责。

## 适用范围

所有包含可执行代码的项目。具体目录位置（同文件、同目录、`tests/`、`src/test/`）
遵循语言惯例，见 [`../languages/`](../languages/)。

## 规则

### MUST

- 项目 MUST 有一条文档化的命令运行全部默认测试，且 CI 运行同一条命令。
- 默认测试 MUST 不依赖外部网络、真实云服务或个人凭据；需要这些的测试 MUST 显式标记并
  默认跳过（如 Rust `#[ignore]`、pytest marker、Go build tag、JUnit tag）。
- 测试 MUST NOT 写入仓库工作区之外的固定路径，临时文件用语言提供的临时目录工具。
- 修复缺陷时 SHOULD 先有可复现的失败测试；若无法自动化，MUST 在 PR 中写明手工复现步骤。

### SHOULD

- 测试 SHOULD 按成本分层：单元测试（快、无 I/O）→ 集成测试（真实依赖的本地替身）→
  端到端测试（完整系统）。分层通过目录或标记区分，而非靠文件名猜测。
- 测试数据 SHOULD 就近存放（如 `tests/fixtures/`、`testdata/`），并保持小而可读。
- 测试名称 SHOULD 描述行为与期望，而不是实现细节。
- 测试 SHOULD 可并行且互不依赖执行顺序。

### MAY

- MAY 设置覆盖率报告；覆盖率阈值只作为信号，不作为唯一合并条件。
- MAY 使用快照测试，但快照变更必须经过人工评审。

## 推荐示例

```text
tests/
├── fixtures/invoice-small.json
└── billing_flow.rs        # 集成测试，使用本地数据库替身
```

## 不推荐示例

- `test_1.py`、`test_new.py` 这类无意义命名。
- 默认测试需要 `AWS_ACCESS_KEY_ID` 才能通过。
- 测试依赖前一个测试写入的全局状态。

## 例外

原型或一次性脚本 MAY 无自动化测试，但 README 需说明其状态。

## 自动检查

`repo_check.py` 在检测到项目但找不到任何测试文件或测试目录时报 `info`
（仅提示，因为部分语言把测试放在源码文件内）。

## 官方参考

核验日期：2026-12-11

- Rust Book，Test Organization：<https://doc.rust-lang.org/book/ch11-03-test-organization.html>
- pytest，Good Integration Practices：<https://docs.pytest.org/en/stable/explanation/goodpractices.html>
- Go，testing 包：<https://pkg.go.dev/testing>
- Maven，Standard Directory Layout：<https://maven.apache.org/guides/introduction/introduction-to-the-standard-directory-layout.html>
