# Consolidation Patterns and Battle-Tested Pitfalls

Hard-won rules for consolidating multi-language monorepos into a clean, **moduleful structured**
architecture without breaking builds, client bundle boundaries, or CI gates. For Rust crates and
workspaces, read [Google Rust Style Guide — Moduleful Reference](rust-moduleful-guide.md) alongside
this file.

## 1. Module layout and naming patterns

### Moduleful Rust hierarchy (`style=moduleful` / `style=dir-mod`)

- **Separate structure from implementation (Google Rust Style Guide):** non-leaf modules (`lib.rs`,
  parent `mod.rs`, or any `.rs` file declaring external non-test submodules) hold only `mod`
  declarations and `pub use` re-exports (plus at most tiny wiring glue). Move structs, handlers,
  router builders, and shared helpers into dedicated leaf modules named after their primary
  user-defined item (for example `handlers/{mod.rs, router.rs, login.rs, register.rs, password.rs}`).
- **Leaf module exceptions:** a module whose only submodule is `#[cfg(test)] mod tests` (inline or
  sibling `tests.rs`) or a cross-language binding module like `#[cxx::bridge]` remains a **leaf
  module** and is permitted to hold full API implementations.
- **Split module pairs (`foo.rs + foo/` or `foo.py + foo/`):** mixing Rust 2018 `foo.rs` +
  `foo/sub.rs` alongside `bar/mod.rs` fragments mental models and often produces redundant names
  like `error/error_tests.rs`.
  - `style=moduleful` / `style=dir-mod`: move `foo.rs` to `foo/mod.rs` and rename
    `foo/foo_tests.rs` to `foo/tests.rs` (updating `mod tests;`). When `foo/` holds multiple
    non-test sibling modules, keep `foo/mod.rs` purely structural (declarations + re-exports) and
    place the primary type/logic in a leaf module named after that item.
  - `style=inline`: when a leaf module plus its tests stays well below `max_lines` (for example
    < 300 lines) and has no non-test submodules, inline `#[cfg(test)] mod tests { ... }` into
    `foo.rs` and remove `foo/`.
- Avoid `#[path = "..."]` attributes in Rust; use standard module resolution.
- When enforcing `style=moduleful` or `style=dir-mod` in Rust, run:
  - `repo-audit --json check non-leaf-impl --root <root> --fail-on-findings`
  - `repo-audit --json check rust-imports --root <root> --fail-on-findings`
  - `cargo clippy --all-targets -- -W clippy::self_named_module_files`
- **Rust import & call-site discipline:** keep one module per `use` statement (no `::` inside
  `{...}`), remove disallowed glob imports (keeping `use super::*`, function-local `use Enum::*`,
  and non-leaf `pub use sub::*`), qualify top-level function calls with their module name
  (`walk::walk_tree(...)`), import type names unqualified, and scope single-use trait imports
  inside function bodies.
- **Distinguish file-depth changes from module-depth changes when restructuring Rust modules:**
  - Moving `src/foo.rs` to `src/foo/mod.rs` keeps Rust module depth unchanged (`super::` still points
    to the same parent module), while increasing filesystem depth by one (so file-relative macros
    like `include_str!` / `include_bytes!` need an extra `../`).
  - Extracting items out of `src/foo/mod.rs` into a child file `src/foo/<child>.rs` increases
    module depth by one: update moved `super::` imports to `crate::`, keep helpers placed in
    `mod.rs` private (children already reach them via `super::`), and use `pub(super)` only on
    items moved into a child module that sibling child modules need to share.

### Redundant parent-prefix filenames (`A/A-B`)

- A directory already establishes the namespace. Rename `snippets/snippets.ts` -> `snippets/templates.ts`,
  `storage/storage-router.ts` -> `storage/router.ts`, `skills/skill-dialog.tsx` -> `skills/dialog.tsx`,
  `mock/mock_tests.rs` -> `mock/tests.rs`, `audit/audit_report.rs` -> `audit/report.rs`.
- When a single directory accumulates 3+ distinct files sharing a sub-domain prefix (`run-events`,
  `run-panel`, `run-steer-bar`), converge them into a dedicated subdirectory
  (`run/{events,panel,steer-bar}`) and strip the prefix.

### Thin re-export shells

- 1–3 line leaf files containing only `pub use ...;` or `export * from ...;` add indirection
  without abstraction.
- Inline the re-export into the parent non-leaf `mod.rs` (keeping internal compatibility paths
  intact) or update callers directly when few exist.
- Exception: intentional framework adapter layers that bind per-app i18n messages, locale getters,
  or CSRF getters to a shared factory (often 5–35 lines) are valid thin adapters.

### Degraded symlinks

- Cross-platform Git checkouts (especially Windows without symlink support) can silently replace
  relative symlinks with plain text files containing `../../target/path.md`.
- Always check `symlinks` and restore valid relative symlinks when the pointed target exists.

## 2. Backend cross-crate / cross-service convergence

- **Push shared infrastructure downward into small, focused crates:** services depend on a shared
  `kernel` / `core` crate, avoiding sideways service-to-service coupling. Apply binding library
  API-design rules from [rust-moduleful-guide.md](rust-moduleful-guide.md) to shared crates, while
  keeping service crates direct and simple.
- **Parameterize service-specific policies via closures or traits:** when extracting HTTP
  request-validation and response-normalization middleware into `kernel`, keep the core schema
  validator, body-limit reader, `204`/`304`/`HEAD` empty-body normalization, and `BoundaryService`
  wrapper in `kernel`, while letting each service inject its own route schema table, custom error
  envelope mapper, bypass predicates (such as multipart or streaming pass-through), and
  `WWW-Authenticate` realm selector.
- **Sync workspace locks:** moving dependencies (like `tower`, `jsonschema`, `http-body-util`) into
  a shared crate changes `Cargo.lock` dependency edges even when all versions already exist in
  `[workspace.dependencies]`. Always run a lockfile-updating check before `--locked` gates.
- **Avoid concurrent `rustup` toolchain races:** if `rust-toolchain.toml` pins a version that is
  not yet installed locally, let the main agent invoke `cargo --version` once before launching
  parallel Rust subagents; otherwise simultaneous downloads collide in `~/.rustup/downloads` and
  leave a half-installed toolchain missing `cargo`.

## 3. Frontend & JS/TS monorepo shared-package extraction

### Strict client/server export separation (no monolithic barrel `index.ts`)

- Never expose a catch-all `index.ts` that re-exports both browser utilities and server/Node
  helpers (`proxy`, `session`, `security-headers`). One stray import pulls server code, secrets, or
  Node built-ins into client bundles and blows up bundle-size budgets.
- Define granular subpath exports in `package.json` (for example `./dates`, `./money`, `./http`,
  `./theme`, `./visit-tracker`, `./server/proxy`, `./server/session`, `./server/security-headers`).
- Keep internal package source imports extensionless (`from "./foo"`).
- Declare every third-party package used by the shared package explicitly in its own `package.json`
  (using workspace `catalog:` when configured) so strict package managers like pnpm never rely on
  phantom dependencies.
- For singleton-sensitive runtimes such as `react`, `react-dom`, and `@tanstack/react-start`
  (which rely on `AsyncLocalStorage` or shared context instances), declare them in
  `peerDependencies` and configure Vite `resolve.dedupe` to prevent duplicate package instances
  across workspace boundaries.
- In Tailwind CSS v4 monorepos, verify that apps scanning shared UI/Markdown components from a newly
  added package include the package's source path via `@source` (or matching content globs) so
  utility classes inside the shared package are not purged.

### Framework AST compilation boundaries (critical for SSR frameworks)

- Meta-frameworks like **TanStack Start**, **Next.js**, and **SvelteKit** strip server-only code
  from client bundles via compile-time AST transforms on **direct top-level calls inside app
  files** (`createMiddleware().server(...)`, `createServerFn().handler(...)`,
  `createServerOnlyFn(...)`).
- **Trap:** Wrapping `createMiddleware().server(...)` inside a helper function exported from
  `@org/app-kit` hides the AST marker from the app's bundler. The bundler then includes the
  middleware's arguments (such as server proxies or sanitizer regexes) inside the browser's
  `index.*.js` chunk—causing both bundle bloat and confidential/server-only string leakage.
- **Fix:** Export pure execution helpers (`runSecurityHeadersRequest`, `runParaglideRequest`,
  `loadSsrSession`, `createServerApiRequester`) from the shared package, and invoke them directly
  inside explicit `createMiddleware().server(...)` / `createServerFn().handler(...)` /
  `createServerOnlyFn(...)` blocks in each app's own `start.ts` and `server/session.ts`.
  Lazy-initialize server singletons (`botGuard`, caches, request readers) inside those server
  callbacks rather than at module top level.

### Workspace wiring checklist when adding a new package

Update all of these together in Wave 2A before migrating apps:

1. Consumer `package.json` files (`"@org/pkg": "workspace:*"`) + lockfile refresh (`pnpm install`,
   then verify `--frozen-lockfile`).
2. Root `typecheck` script (`tsc --noEmit -p packages/<pkg>/tsconfig.json`).
3. Test runner workspace config (e.g. `vitest.config.ts` projects list).
4. Compiler/linter audit scripts (e.g. React Compiler bailout checks, `oxlint`/`eslint`,
   `oxfmt`/`prettier`).
5. CI workflow `paths:` triggers for apps that previously only watched `packages/ui/**` instead of
   `packages/**`.

### Merging diverged UI components (such as Markdown parsers)

- Diff both implementations line by line before merging. Build a superset AST/renderer that
  preserves every unique capability via explicit props/options (e.g. `variant="editorial" | "compact"`,
  `allowRelativeHref`, `highlightColumns`) and union both test suites into the shared package.
- For React Compiler-enabled repos, keep components free of bailout patterns (`try/finally`,
  conditionals or optional chaining inside `try`, inline dynamic `import()`, or mutating memoized
  handles).

## 4. Splitting oversized files without creating fragments

- Aim for cohesive sub-responsibilities named after their primary abstraction:
  - Backend Rust modules: turn a bloated `handlers.rs` or `handlers/mod.rs` into a **moduleful
    tree** (`handlers/{mod.rs, router.rs, login.rs, register.rs, password.rs}`), keeping
    `handlers/mod.rs` purely structural (`mod` declarations + `pub(crate) use` / `pub use`
    re-exports) so callers and OpenAPI contracts stay intact while zero business logic lives in
    the non-leaf hub.
  - Frontend pages: extract pure query/state helpers (`query.ts`), filter bars (`filter-bar.tsx`),
    selection/action bars (`selection-bar.tsx`), and dialogs.
  - Large test suites: extract shared fixtures/harnesses (`test-helpers.ts` or
    `tests/support/<domain>.rs`) and split tests by feature area so every file lands comfortably
    under `0.9 * max_lines`.

## 5. Multi-subagent wave orchestration

Parallelism saves large amounts of time only when file scopes never collide:

| Wave    | Owner              | Allowed file scope                                                                                                                                      | Exit gate before next wave                                                                                          |
| ------- | ------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Wave 1  | Parallel subagents | Disjoint domains: e.g. (A) backend kernel/boundary, (B) oversized backend files in other modules, (C) shared UI package, (D) new shared app-kit package | Each worker reports changed files, exact line counts, and exported API signatures                                   |
| Wave 2A | Main agent         | Root manifests, lockfiles (`pnpm-lock.yaml`, `Cargo.lock`), CI/test/compiler configs                                                                    | Shared packages pass typecheck, unit tests, lint, fmt, and compiler checks                                          |
| Wave 2B | Parallel subagents | Strictly one app or service directory per worker (`apps/web/**`, `apps/agents/**`, `apps/canvas/**`)                                                    | Each app passes its own typecheck, UTC unit tests, lint, fmt, and local build                                       |
| Wave 3  | Main agent         | Cross-cutting fixes, docs sync, final verification                                                                                                      | `repo-audit --json scan --fail-on-findings` clean + full CI-equivalent gates + browser verification on built output |
