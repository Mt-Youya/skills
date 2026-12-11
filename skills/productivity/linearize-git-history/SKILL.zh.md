---
name: linearize-git-history
description: 将包含合并分叉与多分支的 Git 历史安全改写为一条干净的直线提交链，并在保留精确文件树与未提交工作区改动的前提下收拢本地分支。内置离线脚本 `scripts/linearize_commits.sh`，通过保树 `git commit-tree` 重放消除 merge 鼓包，避免重新触发已解决的合并冲突或干扰脏工作区。每当用户要求把 Git Graph 改成一条直线、去掉合并提交与彩色分叉、将特性分支线性化合入 `main`、把多个本地分支收拢成一个干净分支，或发来杂乱 Git Graph 截图请求整理历史时均应触发。不用于仅修正最近一次提交作者（`fix-git-author`）、创建空历史孤立分支（`create-orphan-branch`）或生成提交信息（`gen-commit`）。
license: MIT
compatibility: 需要 git 与 bash（标准 POSIX 工具）。
metadata:
  version: "1.0.0"
  language: "zh-CN"
  canonical: "SKILL.md"
  author: "Cyrus Doyle"
---

# 线性化 Git 提交历史

[English canonical version](SKILL.md)。英文版为权威入口，中英文描述同一工作流，不构成独立技能。技能编写语言不覆盖用户或工作区的回复语言约定。

将存在分叉合并的 Git 提交图安全改写为单父提交直线历史，确保最终文件树逐字节一致，且不触碰任何未提交的工作区改动。

## 核心思路：复用已验证的合并树

直接运行 `git rebase` 会重新应用侧分支补丁，丢弃原合并提交中已经手工解决并验证过的冲突修改，既容易引入静默回归，又往往迫使操作者暂存或折腾脏工作区。

当范围 `base..tip` 是沿第一父链路推进的集成合并（例如多个单提交特性分支依次合并进集成分支）时，每个 merge 提交自身的 `tree` 已经精确记录了解完冲突后的快照。使用 `git commit-tree` 沿第一父链重放并直接复用这些 `tree` 对象：

- 零冲突重解
- 最终文件树逐字节一致（`new_tip^{tree} == old_tip^{tree}`）
- 构造提交对象期间完全不触碰工作区和暂存区

## 1. 先做完整只读探查

在提出任何改写方案前，先全面读取仓库状态：

```bash
git status --short
git diff --cached --stat
git branch -vv -a
git branch --no-merged HEAD
git worktree list
git tag --points-at HEAD
git stash list
git log --all --graph --decorate --oneline -n 30
git log --all --merges --oneline
git show-ref
```

重点确认以下事实：

- **进行中的 Git 操作**：若存在未完成的 merge、rebase、cherry-pick 或 revert，立即停止并告知用户。
- **未合并的本地分支**：查看 `git branch --no-merged HEAD`，凡是包含独立未合并工作的分支必须明确列出，绝不静默删除。
- **远端发布边界**：识别哪些提交已存在于远程跟踪分支（`origin/*`）。改写已推送提交会影响协作者，必须先获得明确授权；同时提醒用户，未清理的远程跟踪引用（如 `origin/<old-branch>`）在 `git log --all` 中仍会显示旧分叉。
- **脏工作区与暂存区**：记录已修改的跟踪文件、已暂存改动与未跟踪文件；在改动任何分支引用前先记录已修改工作区文件的校验和，便于事后证明零丢失。
- **拓扑预检**：对候选 `--base` 与 `--tip` 先运行内置脚本的 `--dry-run`：

```bash
bash <skill-dir>/scripts/linearize_commits.sh --base <base-ref> --tip <tip-ref> --dry-run
```

若预检输出 `WARNING:multi-commit-side`、`WARNING:octopus-merge` 或反转合并（fox-trot merge）报错，或涉及标签、多 worktree 与远端推送，先阅读 [拓扑与边界情况](references/topologies-and-edge-cases.md) 再决定方案。

## 2. 确认高风险与歧义选项

改写历史、推进主分支、删除分支和强推远端均属于高风险操作。凡是用户尚未明确指定的选项，必须先确认再动手：

1. **改写起点（`--base`）**：默认仅改写尚未推送到远端的本地分叉范围（如从 `origin/main` 或 `main` 起）。若要触及已推送提交，必须单独确认。
2. **分支收拢方式**：
   - **合入主分支并删除多余分支（用户要求「只保留一个干净分支」时的常见选择）**：将 `main` 快进到线性化顶端，切换至 `main`，并删除已合入的本地特性分支。
   - **保留双分支**：仅就地拉直当前特性分支，`main` 保持在原提交不动。
3. **提交粒度**：
   - **保留独立线性提交（`--mode first-parent`，默认）**：去除合并提交，按原集成顺序保留每个主线步骤或已合并特性的单父提交。
   - **压缩为单一提交（`--mode squash`）**：将 `base..tip` 全部改动压成一个提交并使用确认后的提交信息。
4. **远端同步边界**：默认只改本地仓库，不推送远程；仅在用户明确授权时执行推送。

确认时明确说明：工作区未提交文件会原样保留，未获授权前不会执行任何远端推送。

## 3. 安全构造线性提交链

优先使用内置脚本 `scripts/linearize_commits.sh`。该脚本只向对象库写入新的提交对象，不改动任何分支引用、暂存区或工作区，并在输出 `NEW_TIP` 前自动校验证明 `new_tip^{tree} == old_tip^{tree}`：

```bash
# 保树第一父线性化（默认）
bash <skill-dir>/scripts/linearize_commits.sh \
  --base <base-ref> \
  --tip <tip-ref>

# 或压缩为单一提交
bash <skill-dir>/scripts/linearize_commits.sh \
  --base <base-ref> \
  --tip <tip-ref> \
  --mode squash \
  --message "<commit message>"
```

更新分支引用前核对脚本输出：

- 确认 `TREE_VERIFIED=true`。
- 确认 `NEW_TIP` 非空；若 `ALREADY_LINEAR=true`，除非仍需收拢分支，否则无需制造无意义的提交哈希变更。
- 检查 `git log --shortstat --format="%h %P | %s" <base-oid>..<new-tip>`，确认每个提交均有合理的文件变更统计且无意外空提交。

如果用户明确希望将多提交侧分支展开为每一条细粒度子提交（而非每个合并集成点保留一条提交），按 [拓扑与边界情况](references/topologies-and-edge-cases.md) 中的临时 worktree 重放流程处理，并在收尾同样强制校验最终 tree 与 `OLD_TIP` 完全一致。

## 4. 原子更新引用并收拢分支

移动分支前先记录：

- `OLD_HEAD`（`git rev-parse HEAD`）
- `OLD_TREE`（`git rev-parse HEAD^{tree}`）
- `OLD_TARGET_OID`（目标分支当前 OID，例如 `main`）
- 已修改工作区文件的校验和（`shasum -a 256 <files>`）

当工作区有未提交修改且需要切换分支时，先确认暂存区为空。由于 `NEW_TIP^{tree}` 与 `OLD_HEAD^{tree}` 逐字节一致，直接推进目标分支并切换即可无损保留全部未暂存修改与未跟踪文件，无需 `git stash`：

- **合入 `main` 并删除本地特性分支**：

  ```bash
  git update-ref -m "linearize <source-branch> onto main" refs/heads/main "<NEW_TIP>" "<OLD_MAIN_OID>"
  git switch main
  git branch -D <source-branch>
  ```

- **就地拉直当前分支**：

  ```bash
  git update-ref -m "linearize <current-branch> from <OLD_HEAD>" "refs/heads/<current-branch>" "<NEW_TIP>" "<OLD_HEAD>"
  ```

  因为 `NEW_TIP^{tree}` 与 `OLD_HEAD^{tree}` 完全相同，原子更新当前分支引用后暂存区和工作区天然保持一致，不会丢弃任何改动。

绝不删除正被其他 worktree 检出的分支；执行 `git branch -D` 前务必先确认 `git diff <OLD_HEAD> <NEW_TIP>` 为空。

## 5. 五项验收与结果汇报

引用更新完成后执行以下五项核查：

1. **提交图形态**：`git log --all --graph --decorate --oneline -n 20` 为干净直线。
2. **合并提交清零**：`git log --merges --oneline <base-oid>..HEAD`（若要求全库拉直则加 `--all`）输出为空。
3. **文件树一致**：`git rev-parse HEAD^{tree}` 等于 `OLD_TREE`，且 `git diff <OLD_HEAD> HEAD` 输出为空。
4. **分支清单**：`git branch -vv -a` 精确匹配约定的本地分支结构。
5. **工作区完好**：`git status --short` 与先前记录的文件校验和确认所有未提交文件分毫未损。

汇报时简明给出：

- 最终线性提交图与提交数
- 更新或删除的分支，以及远端是否保持未改动
- 文件树零差异证明（`OLD_TREE == NEW_TREE`）与工作区完好确认
- 可用于通过 `git reflog` 回退的 `OLD_HEAD` OID，以及后续如需同步远端时的安全命令（本地超前未推送 `main` 时执行普通 `git push`；若获授权改写已推送分支，则使用 [拓扑与边界情况](references/topologies-and-edge-cases.md) 中的精确旧 OID `--force-with-lease` 命令）。
