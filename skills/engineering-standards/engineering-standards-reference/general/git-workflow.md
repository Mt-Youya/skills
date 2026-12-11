# Git 工作流

## 目的

让历史可读、可回溯、可安全回退，并让评审聚焦在小而完整的改动上。

## 适用范围

所有使用 Git 的仓库。具体托管平台（GitHub、GitLab 等）的设置以团队选择为准。

## 规则

### MUST

- 默认分支（如 `main`）MUST 受保护：禁止强制推送，合并前 MUST 通过 CI 门禁。
- 每个提交 MUST 只包含一个逻辑改动，且提交后仓库 SHOULD 仍可构建。
- 提交 MUST NOT 包含密钥、构建产物或与改动无关的格式化噪音。
- 改写已推送的共享分支历史 MUST 事先告知协作者。

### SHOULD

- 提交信息 SHOULD 采用 Conventional Commits 风格：`<type>(<scope>): <summary>`，
  `type` 取 `feat`、`fix`、`docs`、`refactor`、`test`、`build`、`ci`、`chore` 等。
- 改动 SHOULD 通过短生命周期分支 + Pull/Merge Request 合入，并至少一人评审。
- PR SHOULD 说明动机、改动范围、验证方式，涉及破坏性变更时写明迁移步骤。
- 合并策略 SHOULD 在仓库内统一（squash 或 rebase 或 merge commit 选其一为默认）。

### MAY

- MAY 使用 `CODEOWNERS` 为目录指定评审人，Monorepo 中尤其有用。
- MAY 用 Changesets、release-please 等工具从提交或变更文件生成版本与变更日志。

## 推荐示例

```text
feat(billing): support proration for mid-cycle upgrades
fix(cli): handle empty config file without panic
```

## 不推荐示例

```text
update
wip
fix stuff and refactor and bump deps
```

## 例外

个人实验仓库 MAY 直接推送默认分支，但一旦有协作者即应开启保护。

## 自动检查

`repo_check.py` 不检查 Git 历史。提交信息格式可在 CI 用 commitlint 等工具检查，
分支保护在托管平台配置。

## 官方参考

核验日期：2026-12-11

- Conventional Commits 1.0.0：<https://www.conventionalcommits.org/en/v1.0.0/>
- GitHub Docs，About protected branches：<https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches>
- GitHub Docs，About code owners：<https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-code-owners>
