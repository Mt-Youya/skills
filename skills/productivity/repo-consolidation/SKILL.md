---
name: repo-consolidation
description: Audits and consolidates repository structure across monorepos and multi-module codebases using the offline Rust CLI `repo-audit`. Finds and cleans up split module pairs (such as foo.rs + foo/), redundant directory-prefix filenames (A/A-B), thin re-export wrappers, duplicated utilities or middleware across apps/crates/packages, flat prefix clusters, oversized files exceeding a line budget, and degraded symlinks. Supports flexible invocation parameters (mode, scope, checks, max_lines, style, shared_target, parallel, verify). Use whenever the user asks to audit what can be consolidated, deduplicate shared code across apps or services, split oversized files, clean up messy directory layouts, extract a shared package/kernel module, or run a repo-wide structural cleanup—even if they start by asking whether two specific files should be merged. Skip for isolated bug fixes, single-feature additions, or pure visual styling tweaks.
license: MIT
metadata:
  version: "1.1.0"
  language: "en"
  translations: "zh-CN: SKILL.zh.md"
  author: "Cyrus Doyle"
---

# Repository Consolidation & Modularity

[Chinese version](SKILL.zh.md). English is the canonical entry point; both versions describe the same workflow. Authoring language does not override the user's or workspace's response-language instructions.

Consolidate repositories systematically using the offline composable Rust CLI `repo-audit` (source in [cli/README.md](cli/README.md)), parameterized scope, strict client/server and package boundaries, wave-based parallel execution, and full repository gate verification.

## 1. Verify the installed CLI first

Prefer the installed `repo-audit` binary on `PATH` so scans run cleanly from any repository:

```bash
command -v repo-audit && repo-audit --json doctor --root <repo-root>
```

If `repo-audit` is not on `PATH` yet, build and install it once from `<skill-dir>/cli`:

```bash
(cd <skill-dir>/cli && make install-local)
```

`repo-audit` runs completely offline with no auth (`auth.required = false`). Optional defaults load from `<root>/.repo-audit.toml` and `~/.repo-audit/config.toml` (CLI flags > `REPO_AUDIT_*` env > project config > user config > built-in defaults).

## 2. Parse invocation parameters

Accept parameters as `key=value` pairs, CLI-style flags (`--mode execute`), or natural language, filling omitted fields with safe defaults. State the resolved parameters concisely before acting.

| Parameter       | Default       | Accepted values                                                                                                               | Purpose                                                                                                                         |
| --------------- | ------------- | ----------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `mode`          | `audit`       | `audit` \| `plan` \| `execute`                                                                                                | `audit` reports findings without editing files; `plan` emits a wave plan for approval; `execute` applies changes and verifies   |
| `scope`         | `.`           | Comma-separated paths (e.g. `server/,apps/web`)                                                                               | Limits scanning and edits to selected directories                                                                               |
| `checks`        | `all`         | `all` or subset of `module-pairs`, `prefix-repeat`, `thin-wrappers`, `cross-dup`, `prefix-clusters`, `line-limit`, `symlinks` | Picks which structural smells to inspect or fix                                                                                 |
| `max_lines`     | `500`         | Positive integer, or `0` to disable                                                                                           | Single-file line budget; split targets aim for `min(max_lines - 50, floor(max_lines * 0.9))`                                    |
| `style`         | `auto`        | `auto` \| `dir-mod` \| `inline`                                                                                               | Module organization preference: match repo convention, converge into `dir/{mod.rs,tests.rs}`, or inline small modules           |
| `shared_target` | `auto`        | `auto` \| `existing` \| `new:<path>` \| `none`                                                                                | Where cross-package duplicates land: infer best fit, reuse existing shared package/kernel, create a named package, or skip      |
| `parallel`      | `auto`        | `auto` \| `off` \| `max=<N>`                                                                                                  | Wave-based subagent concurrency when independent domains exist                                                                  |
| `verify`        | `auto`        | `auto` \| `full` \| `fast` \| `none`                                                                                          | Verification depth: auto-detect repo CI gates (+ browser check if UI/SSR changed), force full gates, fast local checks, or skip |
| `exclude`       | repo defaults | Comma-separated directory names                                                                                               | Extra directories skipped during scanning                                                                                       |

Read [parameters and presets](references/parameters-and-presets.md) for natural-language mapping rules and presets.

**Safety default:** Stay in `mode=audit` for open-ended questions ("what else can be consolidated?", "should these two be merged?"). Edit files or run non-dry-run `fix` commands only when the user authorizes execution or passes `mode=execute`.

## 3. Discover, scan, and verify candidates with `repo-audit`

Compose narrow read-only commands in order instead of guessing from partial directory listings:

```bash
# 1. Discover workspace units and baseline config
repo-audit --json doctor --root <repo-root>
repo-audit --json workspaces list --root <repo-root>

# 2. Run the scoped structural audit (or focus on one category with `check`)
repo-audit --json scan --root <repo-root> --scope "<scope>" --checks "<checks>" --max-lines <max_lines>
repo-audit --json check line-limit --root <repo-root> --scope "<scope>" --max-lines <max_lines>

# 3. Drill into candidates before proposing changes
repo-audit --json resolve <name-or-path> --root <repo-root> --scope "<scope>"
repo-audit --json diff-pair <file-a> <file-b> --root <repo-root>
repo-audit --json inspect <rel-path> --root <repo-root> --from 1 --limit 120
```

- Use `diff-pair` on `SAME_ROLE` cross-package matches to verify real logic overlap (line Jaccard similarity and unique lines) before recommending shared extraction.
- Use `inspect` as the bounded raw escape hatch when reading exact lines without broad re-discovery.
- Always preview symlink repairs first with `repo-audit --json fix symlinks --root <repo-root> --dry-run` before running without `--dry-run`.
- Read repository rules (`AGENTS.md`, `CLAUDE.md`, CI workflows, workspace manifests, lockfiles, and bundle/linter configs) so consolidation fits existing gates.

## 4. Classify findings into four tiers

1. **Low-risk local hygiene:** split module pairs (`foo.rs + foo/`), directory-prefix repetition (`A/A-B`), broken or degraded symlinks, and single-line re-export shells.
2. **Backend/service convergence:** duplicated middleware, request/response boundary wrappers, and shared domain helpers that belong in an existing core/kernel library.
3. **Frontend/monorepo convergence:** identical or near-identical utilities, stores, SSR helpers, and UI primitives duplicated across apps; plus flat same-prefix file clusters inside feature directories.
4. **Line-budget splits:** files exceeding `max_lines`, split along cohesive domain responsibilities rather than arbitrary line slices.

If `mode=audit`, stop here and present the tiered table with exact paths, line counts, concrete options, and tradeoffs. If `mode=plan`, add the wave breakdown and ask for confirmation.

## 5. Execute with wave isolation (`mode=execute`)

Read [consolidation patterns and pitfalls](references/consolidation-patterns.md) before touching shared packages, SSR frameworks, or multi-crate workspaces.

When `parallel` allows subagents and the plan touches multiple independent areas, execute in **strictly ordered waves with disjoint file ownership**:

1. **Wave 1 — Foundations & isolated splits (parallel):** sink shared backend middleware/helpers into kernel, split oversized backend files in disjoint directories, extract shared UI components, and scaffold any new shared package (without editing consumer apps or root lockfiles yet).
2. **Wave 2A — Central workspace wiring (main agent, single-threaded):** update manifests (`package.json`, `Cargo.toml`, `tsconfig`, test/linter/compiler configs, CI `paths`), refresh lockfiles (`pnpm install`, `cargo check`), warm up pinned toolchains (e.g. `rustup`) if needed, and verify shared packages pass their own checks.
3. **Wave 2B — Consumer migration & local cleanup (parallel):** assign one worker per app or service directory (zero overlapping files) to wire shared packages, fix prefix repeats, converge prefix clusters, and split oversized app files.
4. **Wave 3 — Integration, docs sync, and verification (main agent):** re-run `repo-audit --json scan --fail-on-findings` to confirm target categories dropped to zero, sync architecture docs/rules referencing moved paths, and run full gates.

## 6. Close the verification loop and report accurately

- **Structural regression check:** `repo-audit --json scan --root <repo-root> --scope "<scope>" --checks "<checks>" --max-lines <max_lines> --fail-on-findings`.
- **Static & unit gates:** formatting, linting (including `cargo clippy --all-targets -- -W clippy::self_named_module_files` for `style=dir-mod` Rust repos), framework compiler checks (React Compiler, i18n), workspace type checks, and CI-equivalent test suites (`TZ=UTC`, test DB URLs).
- **Build & boundary checks:** full workspace builds, client bundle forbidden-term/server-leakage scans, and bundle-size budgets.
- **Browser check:** when web UI, routing, SSR middleware, or client state changed and browser tools are available, exercise real user flows on built output across desktop and mobile viewports plus HTTP security headers, then clean up temporary servers and `/tmp/` files.
- **Delivery report:** state resolved parameters, consolidated items with before/after paths and line counts, verification results, and any unverified boundaries. Never commit, push, or rewrite Git history without explicit authorization in the current turn.
