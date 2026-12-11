# Topologies and Edge Cases

Consult this guide when `scripts/linearize_commits.sh --dry-run` emits warnings or errors, or when the repository has extra constraints such as published commits, multi-commit side branches, worktrees, tags, or commit signing.

## 1. Parallel single-commit feature merges (ideal fast path)

Shape:

```text
*   M2 Merge branch 'feat/b' into feat/work
|\
| * B  feat(b): ...
* | C2 feat: ...
|/
*   M1 Merge branch 'feat/a' into feat/work
|\
| * A  feat(a): ...
* | C1 feat: ...
|/
* BASE
```

Each merge has 2 parents and `git rev-list --count p1..p2 == 1` with zero nested merges.

- `scripts/linearize_commits.sh --base BASE --tip HEAD` handles this directly.
- Every prefix commit before `M1` is reused unchanged (`REUSE`).
- Each merge commit becomes a single-parent commit using the merge's exact `tree`, the side commit's author and commit message, and the merge's committer timestamp (preserving monotonic integration order).
- Conflict resolutions recorded inside `M1`/`M2` are preserved automatically without re-merging.

## 2. Multi-commit side branches (`WARNING:multi-commit-side`)

When `git rev-list --count p1..p2 > 1` (or `p1..p2` contains nested merges), there are two valid linearizations. Present both options clearly to the user:

### Option A: One linear commit per merged feature (recommended for clean graphs)

- Run `scripts/linearize_commits.sh` as-is (`--merge-meta auto` or `--merge-meta merge`).
- Each merge becomes one single-parent commit whose tree matches the conflict-resolved merge commit and whose message comes from the merge commit (or optionally a curated summary).
- Advantage: zero conflict re-resolution, guaranteed identical intermediate and final trees.

### Option B: Unpack every side-branch commit individually

Use this only when the user explicitly wants every sub-commit from the side branch preserved as separate commits on the straight line.

1. Never rebase inside a dirty primary working tree. Create a detached temporary worktree:

   ```bash
   WT_DIR=$(mktemp -d /tmp/git-linearize-wt-XXXXXX)
   git worktree add --detach "$WT_DIR" "<OLD_HEAD>"
   ```

2. Before rebasing, inspect `git log --merges --remerge-diff "<BASE_OID>..<OLD_HEAD>"` to surface prior conflict resolutions or manual merge-commit edits, then rebase inside the temporary worktree with explicit flags so user Git config (such as `rebase.rebaseMerges`, `rebase.updateRefs`, or `rerere.enabled`) cannot alter behavior:

   ```bash
   git -C "$WT_DIR" -c rerere.enabled=false rebase \
     --no-rebase-merges --no-update-refs --no-fork-point \
     "<BASE_OID>"
   ```

3. Resolve any conflicts carefully. After the rebase completes, verify tree equality against `<OLD_HEAD>`:

   ```bash
   git -C "$WT_DIR" diff "<OLD_HEAD>" HEAD
   ```

   If the diff is non-empty, inspect whether an earlier merge conflict resolution was lost during rebase before accepting the result.

4. Record `NEW_TIP=$(git -C "$WT_DIR" rev-parse HEAD)`, remove the temporary worktree (`git worktree remove "$WT_DIR"`), then atomically update refs in the primary repository and run the standard verification checks.

## 3. Reversed / fox-trot merges (first-parent guard)

A fox-trot merge occurs when `main` is merged into a feature branch and the resulting branch is merged back or treated as the tip without `main` sitting on its first-parent lineage. `scripts/linearize_commits.sh` detects this and exits cleanly rather than corrupting ancestry.

Handle it in one of two ways:

- **Squash**: run `scripts/linearize_commits.sh --base <BASE> --tip <TIP> --mode squash --message "<msg>"` to produce one clean commit directly on top of `<BASE>` with exact tree equality.
- **Worktree linear rebase**: inspect `git log --graph --oneline <BASE>..<TIP>`, confirm commit order with the user, rebase in a temporary detached worktree onto `<BASE>`, and verify `git diff <OLD_TIP> <NEW_TIP>` is empty before updating refs.

## 4. Octopus merges (`WARNING:octopus-merge`)

A merge commit with 3+ parents (`parent_count > 2`) cannot unambiguously attribute metadata to a single side branch.

- `scripts/linearize_commits.sh` keeps the octopus merge's exact `tree` and inherits its author, committer, and message.
- Ask the user whether to keep that single consolidated commit (zero conflict risk) or unpack constituent branches via a temporary worktree rebase.

## 5. Already-pushed remote branches and safe force-push

Default behavior is **local-only**. Never rewrite commits reachable from `origin/*` or push rewritten history unless the user explicitly authorizes it.

When the user explicitly authorizes rewriting and updating an existing remote branch:

1. Record the remote's current OID **before** updating local refs:

   ```bash
   REMOTE_OID=$(git ls-remote --heads <remote> "<remote-branch>" | awk '{print $1}')
   ```

2. Verify `<REMOTE_OID>` matches the expected pre-rewrite tip (`OLD_HEAD` or the expected shared base). Stop if the remote has diverged with unseen commits.
3. Push using an explicit compare-and-swap lease (never bare `--force` or unanchored `--force-with-lease`):

   ```bash
   git push --force-with-lease="refs/heads/<remote-branch>:<REMOTE_OID>" <remote> "HEAD:refs/heads/<remote-branch>"
   ```

4. Read back `git ls-remote --heads <remote> "<remote-branch>"` and confirm it equals local `HEAD`. Warn the user that collaborators on that branch must re-sync (`git fetch && git reset --hard <remote>/<branch>` or rebase).

If local `main` was fast-forwarded strictly ahead of `origin/main` (i.e., `origin/main` was the `--base` and was never rewritten), no force push is required—a normal `git push` publishes cleanly whenever the user chooses.

## 6. Multiple worktrees, tags, staged changes, and commit signing

- **Other worktrees**: check `git worktree list`. Git refuses to delete or safely switch a branch checked out in another worktree. Report the worktree path and confirm how the user wants to handle it before touching that branch.
- **Tags on rewritten commits**: check `git tag --merged <OLD_HEAD>` against `<BASE_OID>..<OLD_HEAD>`. Rewriting commits leaves existing tags pointing at the old commit IDs (which also keeps old branch lines visible in `git log --all`). Report any affected tags and ask whether to leave, move, or delete them. Treat already-pushed release tags as immutable by default; when moving a local annotated tag, recreate it with `git tag -f -a` (or `-s` if previously signed) rather than downgrading it to a lightweight tag, and verify whether the target commit preserves the original tagged tree.
- **Non-empty staging area (index)**:
  - Updating the current branch ref in place when `NEW_TIP^{tree} == OLD_HEAD^{tree}` preserves staged changes, **provided** you use `git update-ref` and do not run `git reset` or `git checkout`.
  - Switching to another branch with `git switch` while files are staged may carry staged changes across branches; inspect `git diff --cached --stat` before switching and verify `git diff --cached` matches identically afterward.
- **GPG / SSH commit signing**: `scripts/linearize_commits.sh` checks `commit.gpgsign` automatically and passes `-S` to `git commit-tree` when enabled (or override explicitly with `--gpg-sign` / `--no-gpg-sign`). If signing fails due to a locked agent or missing key, report the failure instead of silently disabling signing.
- **Recovery**: avoid leaving lingering `refs/backups/*` refs behind, because `git log --all` will continue displaying the old branched graph through them. Deleting a branch removes its branch reflog, while `HEAD`'s reflog (and `main`'s reflog) still retain `OLD_HEAD` and `OLD_MAIN_OID` until `git gc` expires unreachable objects. Always include `OLD_HEAD` and `OLD_MAIN_OID` in the final report so the user can restore immediately via:

  ```bash
  git branch restore-backup <OLD_HEAD>
  ```
