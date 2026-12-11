# repo-audit

Offline composable Rust CLI for repository structure auditing, Google Rust Style Guide moduleful
conformance checks, duplicate discovery, file-size enforcement, and safe symlink repair. Semantic
refactoring and architectural judgment remain the agent's job.

Its own crate layout (`src/audit/`, `src/cli/`, `src/config.rs`) follows the same moduleful
structured conventions it enforces: non-leaf `mod.rs` and `lib.rs` files hold declarations and
re-exports only, leaf modules are named after their primary abstraction, and imports stay
module-granular without glob imports.

## Install and verify

Build from this directory with Rust/Cargo. Cargo downloads locked dependencies on the first build.

```sh
make install-local
# Ensure ~/.local/bin is on PATH.
cd /tmp
command -v repo-audit
repo-audit --help
repo-audit --json doctor
```

Use `PREFIX=/another/prefix make install-local` to install into another prefix. Runtime requires
no network access, credentials, Python, or Node.js.

## Command surface

| Command                                                                                                                       | Contract                                                                                                                                                      |
| ----------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `doctor [--root DIR]`                                                                                                         | Probe environment, root validity, workspace count, config files, and offline auth-not-required state                                                          |
| `workspaces list [--root DIR] [--limit N]`                                                                                    | Discover monorepo units (`apps/*`, `packages/*`, `crates/*`, `services/*`, `libs/*`) with ecosystem and line counts                                           |
| `scan [--root DIR] [--scope PATHS] [--checks LIST] [--max-lines N] [--max-non-leaf-lines N] [--limit N] [--fail-on-findings]` | Run all or selected structural checks across Rust/TS/JS/Python/Go/Shell                                                                                       |
| `check <CATEGORY> [--root DIR] [--scope PATHS] [--max-lines N] [--max-non-leaf-lines N] [--fail-on-findings]`                 | Run one category: `module-pairs`, `prefix-repeat`, `thin-wrappers`, `cross-dup`, `prefix-clusters`, `line-limit`, `symlinks`, `non-leaf-impl`, `rust-imports` |
| `resolve <QUERY> [--root DIR] [--scope PATHS]`                                                                                | Resolve a module name, filename, or relative path fragment into canonical target metadata                                                                     |
| `inspect <PATH> [--root DIR] [--from N] [--to N] [--limit 200]`                                                               | Raw read-only escape hatch: metadata plus a bounded numbered line slice inside `root`                                                                         |
| `diff-pair <FILE_A> <FILE_B> [--root DIR]`                                                                                    | Compare two suspected duplicate files by SHA-256, line counts, and non-blank line Jaccard similarity                                                          |
| `fix symlinks [--root DIR] [--scope PATHS] [--path FILE] [--dry-run]`                                                         | Narrow explicit write: restore plain-text degraded relative symlinks (preview with `--dry-run` first)                                                         |

Use `repo-audit <command> --help` for full flags. `--json` is global and works before or after
the subcommand.

## Configuration precedence

The CLI runs completely offline and needs no authentication (`auth.required = false`). Optional
defaults resolve in this precedence order (highest wins):

1. CLI flags (`--max-lines`, `--max-non-leaf-lines`, `--min-cluster`, `--min-dup-lines`, `--exclude`, `--checks`)
2. Environment variables (`REPO_AUDIT_MAX_LINES`, `REPO_AUDIT_MAX_NON_LEAF_LINES`, `REPO_AUDIT_MIN_CLUSTER`, `REPO_AUDIT_MIN_DUP_LINES`, `REPO_AUDIT_EXCLUDE`, `REPO_AUDIT_CHECKS`)
3. Project config: `<root>/.repo-audit.toml`
4. User config: `~/.repo-audit/config.toml`
5. Built-in defaults (`max_lines = 500`, `max_non_leaf_lines = 20`, `min_cluster = 3`, `min_dup_lines = 15`, `checks = ["all"]`)

Example `.repo-audit.toml`:

```toml
max_lines = 450
max_non_leaf_lines = 0
min_cluster = 3
min_dup_lines = 15
exclude = ["generated", "third_party"]
```

## JSON and exit policy

`--json` emits exactly one CLI envelope object to stdout; diagnostics never leak extra lines to
stdout.

Success envelope:

```json
{ "ok": true, "data": { "mode": "offline", "auth": { "required": false, "source": "not_required" } } }
```

Error / failed-check envelope (`--fail-on-findings` preserves full `data` alongside `error`):

```json
{ "ok": false, "error": { "code": 1, "message": "3 structural finding(s) detected" }, "data": { "total_findings": 3 } }
```

Exit codes:

- `0`: command succeeded (including empty results when `--fail-on-findings` is off)
- `1`: operational error, missing root, path traversal rejection, or `--fail-on-findings` triggered
- `2`: CLI argument parsing error

Examples for every command family:

```sh
repo-audit --json doctor --root /work/repo
repo-audit --json workspaces list --root /work/repo --limit 50
repo-audit --json scan --root /work/repo --scope server/,apps/web --max-lines 500
repo-audit --json check non-leaf-impl --root /work/repo --scope server/ --max-non-leaf-lines 0 --fail-on-findings
repo-audit --json check rust-imports --root /work/repo --scope server/ --fail-on-findings
repo-audit --json resolve error --root /work/repo --scope server/
repo-audit --json inspect server/crates/kernel/src/error/mod.rs --root /work/repo --from 1 --limit 80
repo-audit --json diff-pair apps/web/src/lib/http.ts apps/agents/src/lib/http.ts --root /work/repo
repo-audit --json fix symlinks --root /work/repo --dry-run
```

## Development

```sh
make check
```

Tests run against temporary synthetic repositories and never touch real project trees.
