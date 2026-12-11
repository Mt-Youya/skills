# CI 基础质量门禁

## 目的

用自动化保证合入默认分支的代码至少满足格式、静态检查、测试和构建四类基线。

## 适用范围

所有有协作者或对外发布的仓库。各语言的具体命令见语言规范的“自动检查”一节。

## 规则

### MUST

- CI MUST 在每个合入默认分支的 PR 上运行，失败即阻止合并。
- 门禁 MUST 至少覆盖：
  1. 格式检查（只检查，不改写）；
  2. 静态检查 / Lint（警告视为失败的范围需明确）；
  3. 默认测试集；
  4. 构建（含锁文件不可变安装）。
- CI 使用的命令 MUST 能在本地原样运行；README 或 CONTRIBUTING 中写明。
- 工具链版本 MUST 与仓库内固定的版本一致。

### SHOULD

- 门禁顺序 SHOULD 由快到慢，快检查失败即停止。
- Monorepo SHOULD 按变更路径只运行受影响项目的门禁，但默认分支合并后或定时任务 SHOULD 跑全量
  （见 [../repository-types/multi-language-monorepo.md](../repository-types/multi-language-monorepo.md)）。
- 依赖缓存 SHOULD 以锁文件哈希为键。
- SHOULD 在 CI 中运行依赖漏洞与许可证检查（见 [security-and-licensing.md](security-and-licensing.md)）。
- 结构检查脚本 `repo_check.py` SHOULD 以 `--fail-on error` 模式接入 CI。

### MAY

- MAY 增加覆盖率、基准回归、文档链接检查等门禁，但需说明失败处理方式。
- MAY 允许某些检查只报告不阻塞，前提是有人负责跟进。

## 推荐示例

```yaml
# GitHub Actions 片段（示意，命令按语言替换）
jobs:
  check:
    steps:
      - uses: actions/checkout@v4
      - run: cargo fmt --all --check
      - run: cargo clippy --workspace --all-targets --locked -- -D warnings
      - run: cargo test --workspace --locked
      - run: python3 path/to/repo_check.py --fail-on error .
```

## 不推荐示例

- CI 中执行 `cargo fmt`（会改写文件）而不是 `--check`。
- CI 用 `pnpm install`（会更新锁文件）而不是 `--frozen-lockfile`。
- 门禁只在本地脚本里，CI 只做构建。

## 例外

文档-only 改动 MAY 通过路径过滤跳过代码门禁，但保留链接或格式检查。

## 自动检查

`repo_check.py` 检查是否存在常见 CI 配置（`.github/workflows/`、`.gitlab-ci.yml` 等），
缺失时报 `warning`。

## 官方参考

核验日期：2026-12-11

- GitHub Actions 文档：<https://docs.github.com/en/actions>
- GitLab CI/CD 文档：<https://docs.gitlab.com/ci/>
- GitHub Actions，paths 过滤：<https://docs.github.com/en/actions/writing-workflows/workflow-syntax-for-github-actions#onpushpull_requestpull_request_targetpathspaths-ignore>
