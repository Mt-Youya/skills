---
name: linearize-git-history
description: Straightens branched Git merge history into a single clean linear commit line and consolidates local branches safely while preserving exact file trees and uncommitted working-tree changes. Uses tree-preserving `git commit-tree` replay (bundled script `scripts/linearize_commits.sh`) to eliminate merge bubbles without re-triggering resolved merge conflicts or touching dirty working trees. Use whenever the user asks to flatten a Git graph into a straight line, remove merge commits or branch bubbles, linearize a feature branch onto `main`, collapse multiple local branches into one clean branch, or tidy up a messy Git graph screenshot. Skip for single-commit author fixes (`fix-git-author`), empty orphan branches (`create-orphan-branch`), or commit message generation (`gen-commit`).
license: MIT
compatibility: Requires git and bash (standard POSIX utilities).
metadata:
  version: "1.0.0"
  language: "en"
  translations: "zh-CN: SKILL.zh.md"
  author: "Cyrus Doyle"
---

# Linearize Git History

[Chinese version](SKILL.zh.md). English is the canonical entry point; both versions describe the same workflow. Authoring language does not override the user's or workspace's response-language instructions.

Turn a branched Git merge graph into a clean, single-parent straight line with byte-for-byte identical final file contents and zero disruption to uncommitted work.

## Core insight: preserve verified merge trees

A naive `git rebase` replays side-branch patches from scratch, discarding manual conflict resolutions already recorded in merge commits and risking silent regressions or dirty working-tree stashing issues.

When a range `base..tip` consists of first-parent integration merges (such as parallel single-commit feature branches merged into an integration branch), each merge commit's `tree` already represents the exact, conflict-resolved snapshot. Replaying the first-parent chain with `git commit-tree` reuses every verified tree directly:

- zero conflict re-resolution
- byte-for-byte identical final tree (`new_tip^{tree} == old_tip^{tree}`)
- zero working-tree or index modifications during object construction

## 1. Read-only inspection first

Inspect the repository completely before proposing any history rewrite:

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

Check these facts immediately:

- **In-progress operations**: stop if a merge, rebase, cherry-pick, or revert is active.
- **Unmerged local branches**: check `git branch --no-merged HEAD` so branches carrying independent work are surfaced explicitly rather than silently deleted.
- **Published boundary**: identify which commits are already on remote tracking branches (`origin/*`). Rewriting published commits affects collaborators and requires explicit confirmation. Note also that untouched remote tracking refs (`origin/<old-branch>`) remain visible in `git log --all` until cleaned up on the remote.
- **Dirty working tree & index**: note modified tracked files, staged changes, and untracked files. Record checksums of modified working-tree files before touching refs so you can prove zero loss afterward.
- **Topology check**: run the bundled script in dry-run mode against the candidate `--base` and `--tip`:

```bash
bash <skill-dir>/scripts/linearize_commits.sh --base <base-ref> --tip <tip-ref> --dry-run
```

If `--dry-run` reports `WARNING:multi-commit-side`, `WARNING:octopus-merge`, or a fox-trot merge error, or if tags/worktrees/remote pushes are involved, read [topologies and edge cases](references/topologies-and-edge-cases.md) before deciding the rewrite strategy.

## 2. Confirm destructive or ambiguous choices

Rewriting history, advancing a main branch, deleting branches, and force-pushing are hard-to-reverse actions. Confirm every choice that the user has not already specified explicitly:

1. **Rewrite scope (`--base`)**: default to the local unpushed range starting at the upstream/mainline base (e.g., `origin/main` or `main`). Confirm before including already-pushed commits.
2. **Branch consolidation**:
   - **Consolidate into mainline (common when asked for "one clean branch")**: fast-forward `main` to the linearized tip, switch to `main`, and delete the merged local feature branch(es).
   - **Keep separate branches**: rewrite only the current feature branch in place and keep `main` untouched.
3. **Commit granularity**:
   - **Preserve individual linear commits (`--mode first-parent`, default)**: remove merge commits while retaining one single-parent commit per mainline step / merged feature.
   - **Single squashed commit (`--mode squash`)**: collapse `base..tip` into one clean commit with an agreed commit message.
4. **Remote boundary**: keep the rewrite local-only by default. Push only when the user explicitly authorizes it.

State clearly that uncommitted working-tree files will remain untouched and no remote push will occur unless requested.

## 3. Construct the linear commit chain safely

Prefer the bundled script `scripts/linearize_commits.sh`. It creates Git commit objects without modifying refs, the index, or working-tree files, and verifies `new_tip^{tree} == old_tip^{tree}` before returning `NEW_TIP`:

```bash
# First-parent tree-preserving linearization (default)
bash <skill-dir>/scripts/linearize_commits.sh \
  --base <base-ref> \
  --tip <tip-ref>

# Or single-commit squash
bash <skill-dir>/scripts/linearize_commits.sh \
  --base <base-ref> \
  --tip <tip-ref> \
  --mode squash \
  --message "<commit message>"
```

Check the output before updating any branch ref:

- Confirm `TREE_VERIFIED=true`.
- Confirm `NEW_TIP` is non-empty and differs from `OLD_TIP` (if `ALREADY_LINEAR=true`, skip unnecessary commit-ID churn unless branch consolidation is still needed).
- Inspect `git log --shortstat --format="%h %P | %s" <base-oid>..<new-tip>` to verify every commit has sensible stats and non-empty diffs.

If the user specifically wants multi-commit side branches unpacked into every individual sub-commit rather than kept as one commit per merge integration, follow the worktree rebase procedure in [topologies and edge cases](references/topologies-and-edge-cases.md) and still enforce the final tree equality check against `OLD_TIP`.

## 4. Update refs and consolidate branches atomically

Before moving any branch, record:

- `OLD_HEAD` (`git rev-parse HEAD`)
- `OLD_TREE` (`git rev-parse HEAD^{tree}`)
- `OLD_TARGET_OID` (current OID of the target branch, e.g., `main`)
- Checksums of any modified working-tree files (`shasum -a 256 <files>`)

Ensure the index is clean if switching branches with a dirty working tree. Because `NEW_TIP^{tree}` equals `OLD_HEAD^{tree}` byte-for-byte, updating the target ref and switching branches preserves all unstaged and untracked files without stashing:

- **Consolidate into mainline (`main`) and delete local feature branch**:

  ```bash
  git update-ref -m "linearize <source-branch> onto main" refs/heads/main "<NEW_TIP>" "<OLD_MAIN_OID>"
  git switch main
  git branch -D <source-branch>
  ```

- **Linearize the current branch in place**:

  ```bash
  git update-ref -m "linearize <current-branch> from <OLD_HEAD>" "refs/heads/<current-branch>" "<NEW_TIP>" "<OLD_HEAD>"
  ```

  When `NEW_TIP^{tree}` equals `OLD_HEAD^{tree}`, updating the current branch ref leaves the index and working tree aligned without resetting or discarding changes.

Never delete a branch checked out in another worktree, and verify `git diff <OLD_HEAD> <NEW_TIP>` is empty before deleting any branch with `-D`.

## 5. Verify and report

Run all five checks after updating refs:

1. **Graph shape**: `git log --all --graph --decorate --oneline -n 20` shows a clean straight line.
2. **Merge count**: `git log --merges --oneline <base-oid>..HEAD` (or `--all` when full-repo linearity was requested) returns empty.
3. **Tree equality**: `git rev-parse HEAD^{tree}` equals `OLD_TREE` and `git diff <OLD_HEAD> HEAD` returns empty.
4. **Branch list**: `git branch -vv -a` reflects the exact requested local branches.
5. **Working tree**: `git status --short` and recorded checksums confirm all uncommitted changes and untracked files remain intact.

Report concisely:

- final linear commit graph and commit count
- branches updated or deleted, and whether remote branches were untouched
- proof of tree equality (`OLD_TREE == NEW_TREE`) and preserved working-tree files
- the recorded `OLD_HEAD` OID available in `git reflog` for recovery, plus the exact next command if the user later wants to push (normal `git push` when fast-forwarding an unpushed `main`, or explicit-lease `--force-with-lease` if rewriting a remote branch as documented in [topologies and edge cases](references/topologies-and-edge-cases.md)).
