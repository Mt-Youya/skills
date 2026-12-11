# Google Rust Style Guide — Moduleful Structured Reference

Distilled from the [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html)
(verified 2026-12-12) for consolidating and structuring Cargo crates and workspaces into a clean,
**moduleful structured** layout.

> **Scope & Platform Distinction:** Apply Google's general Rust rules across Cargo crates and
> workspaces. Rules tagged `[chrome]` or `[Fuchsia]` in the upstream guide (such as Chromium's
> single-directory flat `rust_library` layout, `chromium::import!()`, no `async`/`.await`, and
> `fuchsia_sync::Mutex`) are platform-specific; the upstream guide explicitly notes that Cargo
> crates follow conventional Cargo module directory layouts.

## 1. Library vs. Application Context

Distinguish two tiers before applying API-design rules:

- **Library code** (reusable crates, shared kernels, public SDKs): API-design rules are **binding**.
  Prioritize readability, maintainability, and refactor-friendly Large-Scale Change (LSC) ergonomics.
- **Application code** (single binaries, app-specific services): API-design rules are **strong
  recommendations**. Favor simplicity and directness over premature generalization (for example,
  returning `Vec<T>` or accepting `&[T]` is fine when clearer, and avoid `impl Into<T>` parameters).

## 2. Moduleful Code Organization

### Pure structural non-leaf modules ("Don't implement APIs in non-leaf modules")

- Non-leaf modules (`src/lib.rs`, parent `mod.rs`, or any `.rs` file declaring external non-test
  submodules) hold **module declarations (`mod child;`) and curated re-exports (`pub use ...;`)**.
- Keep API implementations, structs, handlers, and shared helpers inside **leaf modules**.
- **Allowed leaf submodules:** a module containing only `#[cfg(test)] mod tests` (inline or sibling
  `tests.rs`) or cross-language bindings like `#[cxx::bridge]` still counts as a **leaf module**.
- **Allowed non-leaf glue:** tiny wiring code that ties submodules together (such as a minimal
  `fn main()` in `src/main.rs`) is acceptable; enforce with `repo-audit check non-leaf-impl`
  (default threshold `20` implementation lines, `--max-non-leaf-lines 0` for strict hubs).

### Item-named leaf modules & crate granularity

- **Name source files and leaf modules after their primary user-defined item:** e.g., `AuditReport`
  lives in `report.rs` (`mod report;`), `Error` lives in `error.rs` (`mod error;`). Never repeat
  the parent directory prefix (`audit/audit_report.rs` -> `audit/report.rs`).
- **Evaluate crate boundaries first:** consider whether reusable abstractions belong in a small,
  focused workspace crate (improving compilation parallelism and enforcing dependency direction)
  before growing deep submodule trees. Keep types and traits in the same crate when Rust's trait
  coherence rules require it.
- **Keep one module layout style per crate:** use `dir/mod.rs` + leaf submodules consistently under
  `style=moduleful` / `style=dir-mod`, and eliminate split `foo.rs + foo/` pairs. Enforce with
  `cargo clippy --all-targets -- -W clippy::self_named_module_files` and `repo-audit check module-pairs`.

### Import & call-site discipline

Enforced mechanically by `repo-audit check rust-imports` and `rustfmt`:

1. **No glob imports (`use foo::*;`)**, with four explicit exceptions:
   - `use super::*;` inside inline modules (such as `#[cfg(test)] mod tests`)
   - `use EnumName::*;` inside enum method bodies or functions primarily matching that enum
   - `pub use submodule::*;` in non-leaf modules re-exporting leaf APIs
   - Private C++ interop namespace merging
   - Avoid defining custom `prelude` modules.
2. **One module per `use` statement (`imports_granularity = "Module"`):** keep `{...}` free of `::`.
   - Good: `use foo::bar::{Bar, Baz};`
   - Avoid: `use foo::{Foo, bar::Bar};`
3. **Qualify top-level (free) function calls with a module name:** import the module (`use std::mem;`,
   `use crate::audit::walk;`) and call `mem::transmute(y)` / `walk::walk_tree(...)` so unqualified
   lowercase calls signal local functions in the same module.
4. **Import types and traits and use them unqualified:** `use regex::Regex;` -> `Regex` (module
   qualification like `io::Error` or aliasing `use std::io::Error as IoError` is acceptable when
   unqualified names are ambiguous).
5. **Prefer locally-scoped trait imports:** import a trait inside the function body (`use sha2::Digest;`)
   unless its methods are used extensively across the file.

## 3. Ownership, Types, Traits & Function Signatures

- **Ownership & borrowing:** prefer unique ownership and borrowing over `Rc`/`Arc`; avoid `.clone()`
  as a substitute for borrowing unless ownership graphs become unreasonably complex.
- **Flexible immutable references:** accept `&T` (not `&Box<T>`), `&[T]` (not `&Vec<T>`), `&str`
  (not `&String`), and `Option<&T>` (not `&Option<T>`).
- **Iterators vs. collections:** reusable library APIs prefer returning iterators (`impl Iterator`
  or concrete iterator types) and accepting `impl IntoIterator`; application code may use `Vec<T>`
  and `&[T]` when simpler.
- **Explicit semantics:** prefer `enum` over opaque `bool` parameters; use **newtypes** over type
  aliases for distinct semantics or type safety; prefer **named struct fields** over multi-field
  tuples or non-newtype tuple structs.
- **Error contracts:** use `Option` for obvious absence/mismatch, `Result` for recoverable errors
  needing context, and `panic!` only for bugs/violated invariants. Never call `panic::catch_unwind`
  in first-party code.
- **Traits & inherent impls:** prefer `#[derive()]` and standard library traits (`FromStr`,
  `Default`, `PartialEq`, `Hash`) over custom methods; use inherent `impl` blocks rather than
  defining traits merely to organize code; suffix extension traits with `Ext`; implement `Default`
  on all-public-field options structs; pair important `From` impls with explicit `new()` /
  `from_foo()` constructors; implement `is_empty()` alongside `len()`.
- **Stability & safety attributes:** apply `#[non_exhaustive]` to cross-team public enums and
  public-field structs (and list all known variants explicitly before `_` when matching); apply
  `#[must_use]` on pure/error-returning functions and error/lazy types; use `const fn` only when
  constness can be preserved; avoid operator overloading for non-mathematical syntax sugar; avoid
  macros when regular Rust suffices; never run code before `main()`; avoid unstable features.

## 4. Naming, Documentation, Safety & Implementation Hygiene

- **Naming:** constructors use `new()`, `new_with_foo()`, `try_new()` (for `Result`), and
  `from_foo()` (with `From`); getters/setters follow `foo()`, `foo_mut()`, `take_foo()`,
  `set_foo()`, `replace_foo()`, `with_foo()`/`with_mut_foo()`; use descriptive lifetimes when >2 or
  on types; avoid obscure abbreviations.
- **Documentation:** write `//!` module/crate docs and `///` public API docs (omit trivial
  restatements of the identifier); document panics and `# Safety` invariants; use `//` for internal
  implementation notes.
- **Unsafe code:** avoid `unsafe` unless no safe equivalent exists; isolate it behind a safe
  abstraction (ideally in a small low-dependency crate), add `# Safety` docs, `// SAFETY:` comments,
  and a technical justification.
- **Implementation clarity:** annotate types on `.into()`/`.parse()` and complex chains instead of
  overusing inference; prefer pattern matching (`if let` / `let ... else`) over check-then-unwrap;
  prefer `expect("invariant reason")` over `unwrap()`; pass descriptive context strings to `assert!`;
  replace complex side-effecting iterator chains (and chains inside `for` headers) with direct `for`
  loops or named iterator variables; prefer `format!`/`write!` over multi-`+` string concatenation
  or literal `str::replace`.
- **Formatting:** use `rustfmt` (`max_width = 100` in `rustfmt.toml`; use `#[rustfmt::skip]` only
  for deliberate manual alignment or generated code).
