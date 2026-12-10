# Parameters and Presets

`repo-consolidation` accepts explicit `key=value` parameters, CLI-style flags (`--mode execute --max-lines 400`), or natural-language prompts mapped to the same schema. Always print the resolved parameter summary in one compact line before scanning or editing.

## Full parameter reference

| Parameter       | Type        | Default       | Valid values                                                                                                      | Notes                                                                                                                                                    |
| --------------- | ----------- | ------------- | ----------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mode`          | enum        | `audit`       | `audit`, `plan`, `execute`                                                                                        | `audit` never modifies files; `plan` outputs waves and waits for approval; `execute` applies changes and verifies                                        |
| `scope`         | path list   | `.`           | Relative paths separated by `,`                                                                                   | Examples: `server/`, `apps/web,packages/ui`, `crates/kernel/src/error`                                                                                   |
| `checks`        | enum list   | `all`         | `all`, `module-pairs`, `prefix-repeat`, `thin-wrappers`, `cross-dup`, `prefix-clusters`, `line-limit`, `symlinks` | Multiple values separated by `,`                                                                                                                         |
| `max_lines`     | integer     | `500`         | `0` (disable) or `>= 50`                                                                                          | Split target defaults to `min(max_lines - 50, floor(max_lines * 0.9))` to leave safe headroom                                                            |
| `style`         | enum        | `auto`        | `auto`, `dir-mod`, `inline`                                                                                       | Controls how small `foo.rs + foo/` pairs resolve (`dir/{mod.rs,tests.rs}` vs single file with inline tests)                                              |
| `shared_target` | enum / path | `auto`        | `auto`, `existing`, `new:<path>`, `none`                                                                          | `existing` only reuses existing kernel/shared packages; `new:packages/app-kit` creates a dedicated shared package; `none` skips cross-package extraction |
| `parallel`      | enum / cap  | `auto`        | `auto`, `off`, `max=<N>`                                                                                          | Controls wave-based subagent concurrency; falls back to sequential when the host has no subagent tool or scope is small                                  |
| `verify`        | enum        | `auto`        | `auto`, `full`, `fast`, `none`                                                                                    | `auto` runs the repo's matching domain gates (and browser checks when web UI/SSR changes)                                                                |
| `exclude`       | name list   | repo defaults | Extra directory names separated by `,`                                                                            | Merged into `repo-audit`'s default ignore list (`.git`, `node_modules`, `target`, `dist`, `.output`, etc.)                                               |

## Natural-language mapping rules

Map everyday requests cleanly instead of forcing users to memorize flags:

- "Audit / scan / check what else can be consolidated" -> `mode=audit`
- "Propose a consolidation plan first" -> `mode=plan`
- "Go ahead and consolidate everything" -> `mode=execute checks=all`
- "Just clean up naming and `foo.rs + foo/` pairs" -> `mode=execute checks=module-pairs,prefix-repeat,symlinks`
- "Split files over 400 lines in `server/`" -> `mode=execute scope=server/ checks=line-limit max_lines=400`
- "Merge into `dir/{mod.rs, tests.rs}`" -> `style=dir-mod`
- "Merge small tests inline into one file" -> `style=inline`
- "Do not create a new package; only move into existing shared packages" -> `shared_target=existing`
- "Use multiple subagents if helpful" -> `parallel=auto`
- "Run sequentially" -> `parallel=off`

When two interpretations would cause very different diffs (for example `style=dir-mod` vs `style=inline`, or creating a new workspace package vs modifying an existing one), state the tradeoff and ask before executing—unless the user already indicated their preference.

## Ready-made presets

### 1. Whole-repo read-only audit (default)

```text
$repo-consolidation mode=audit scope=. checks=all max_lines=500
```

Produces a 4-tier report with exact paths, line counts, and risk/leverage ratings. Zero file edits.

### 2. Low-risk hygiene cleanup

```text
$repo-consolidation mode=execute checks=module-pairs,prefix-repeat,thin-wrappers,symlinks shared_target=none verify=auto
```

Eliminates split module pairs, repeated directory prefixes, single-line re-export shells, and degraded symlinks without introducing new packages or cross-app coupling.

### 3. Strict line-budget enforcement

```text
$repo-consolidation mode=execute checks=line-limit max_lines=500 parallel=auto verify=full
```

Splits every hand-written source and test file above `max_lines` along domain boundaries while keeping existing public exports and tests intact.

### 4. Full monorepo consolidation (shared kit + middleware sink + splits)

```text
$repo-consolidation mode=execute checks=all max_lines=500 style=dir-mod shared_target=auto parallel=auto verify=full
```

Runs Wave 1 (shared backend kernel + shared frontend package/UI extraction + independent splits) -> Wave 2A (lockfiles, tsconfig, test/linter/CI wiring) -> Wave 2B (parallel per-app migration and subdirectory convergence) -> Wave 3 (audit re-check, docs sync, full gates, browser verification).
