# Rust Conventions

For Rust source, Cargo manifests, and tests, apply the
[review policy](#review-policy-versus-installed-checks) and follow the links that match the change:

- Crate responsibilities and consumers: [crate context](../../crates/README.md) and
  [stage boundaries](../architecture/compiler-stage-boundaries.md).
- Cargo manifests: [workspace dependencies](#workspace-and-dependencies),
  [dependency policy](#dependency-policy), and [TOML conventions](toml.md).
- Modules, declarations, imports, lifetimes, vectors, and whitespace:
  [Rust structure](rust-structure.md). For deviations, follow the
  [existing-layout rules](rust-structure.md#working-with-existing-layouts).
- Public APIs: [exports and imports](#module-export-and-import-conventions) and
  [Rustdoc requirements](documentation.md#rust-code-documentation).
- Implementation and FFI: [errors and safety](#errors-and-safety).
- Tests, attributes, and fixture providers: [Rust tests and fixtures](rust-testing.md).
- AST families and generic stage traits: [compiler source conventions](compiler.md).
- Compiler-stage tests, diagnostics, snapshots, and pipeline fixtures:
  [compiler testing architecture](../architecture/compiler-testing.md).

## Review Policy versus Installed Checks

These Rust policies are blocking review requirements unless marked advisory or threshold-based. They
are project conventions, not universal Rust requirements. Current tooling does not mechanically
cover all of them.

Existing code has policy debt. Do not claim a passing full gate from formatting or a successful
build, silently waive violations, or expand a focused change into a workspace rewrite. Distinguish
manual review, installed tooling, and outstanding source-remediation work when reporting results.

## Workspace and Dependencies

The root [Cargo manifest](../../Cargo.toml) owns workspace metadata, dependency versions, and lint
configuration. Every workspace package must:

- Use Rust 2024 through workspace package metadata.
- Inherit workspace lints with `lints.workspace = true`.
- Declare dependency versions at the workspace root, not in individual member manifests.
- Inherit root-declared dependencies with `workspace = true`, allowing consumer-specific features.
- Apply dependency policies to ordinary, development, build, and target-qualified dependencies,
  including supported aliases and package renames. Do not bypass a rule by renaming a dependency.
- Use descriptive package names, not the generic names `common`, `core`, `shared`, or `utils`.
- Avoid dependency cycles and keep compiler-stage ownership explicit.

`anyhow` is permitted only in binary-only packages. A package exposing a library must not declare it
as a dependency, including through development, build, target-qualified, or renamed entries. Use
specific library error types, usually derived with `thiserror`. A package containing both a library
and a binary is not binary-only. The root workspace dependency declaration may remain for eligible
consumers; it does not itself make a package a consumer.

Follow [TOML conventions](toml.md) for manifest formatting and dependency tables.

## Formatting and Lints

[Rustfmt](../../rustfmt.toml) formats Rust syntax and groups imports.
[Tydi](../../tools/tydi/README.md) then adjusts spacing between declarations and statement groups.
Check both without writing:

```shell
just format::rust --check
```

Builds, tests, and Clippy use the stable toolchain selected by
[rust-toolchain.toml](../../rust-toolchain.toml). See
[contributor setup](../../CONTRIBUTING.md#prerequisites) for the formatter installation and exact
compiler identity. Do not substitute stable rustfmt or silently remove unstable formatting options.

[Workspace lints](../../Cargo.toml) and [Clippy](../../clippy.toml) cover correctness, safety,
documentation, naming, and selected item ordering. Clippy's function-length threshold is separate
from the [source-file length policy](rust-structure.md#file-length). Tydi checks module structure,
declaration and method ordering, test and fixture conventions, and Cargo manifests. The
[workspace overrides](../../tydi.toml) extend its
[built-in defaults](../../tools/tydi/tydi.default.toml).

Strict workspace linting runs Clippy followed by tydi. Use `just lint::clippy --locked` or
`just lint::tydi` for focused checks. Run and report the actual result of the combined gate:

```shell
just lint::rust --locked
```

## Dependency Policy

[deny.toml](../../deny.toml) owns advisory, license, source, wildcard, duplicate-version, and
compiler-stage dependency checks across all features and target graphs, including development
dependencies. Run:

```shell
cargo deny check --warn banned
```

For the focused stage-isolation report, run `cargo deny check --warn banned bans`. Only matched
stage bans are downgraded; unrelated advisory, license, source, and wildcard failures still fail.
Existing policy and graph debt are separate remediation work, not evidence of invalid configuration
or a reason to suppress diagnostics. See the
[stage dependency report](../architecture/compiler-testing.md#stage-dependency-report).

## Acronym Casing

Treat acronyms as words in project-owned Rust types, traits, variants, and aliases, including import
aliases: `Ast`, `AstNode`, `NodeId`, `MirFunction`, `LlvmTarget`, and `IoError`. Keep upstream
identifiers as defined by their owners. Use conventional uppercase acronyms in prose, constants, and
environment variables. Rust identifier changes must not alter diagnostic labels, serialized names,
or external symbols.

Clippy checks exported declarations with aggressive acronym detection. Review import aliases
manually; the lint does not cover them.

## Module Export and Import Conventions

- Library roots expose owning modules rather than directly re-exporting their members. Use
  `pub mod parser;` in `lib.rs`, not `pub use parser::Parser;` or a root-level member glob.
- Non-root facades keep implementation modules private and prefer explicit named member re-exports,
  such as `pub use implementation::{Item, OtherItem};`.
- Member-only wildcard re-exports are permitted when a facade intentionally exposes the complete
  public member set of a cohesive implementation module or generated family. Document that
  exhaustive-export intent in the facade's module documentation; wildcards are not the default
  convenience mechanism.
- Do not export module namespaces from non-root facades, including transitively through wildcard
  re-exports. The exhaustive-member exception does not permit namespace exports.
- Keep public APIs shallow and intentional. A Typhon library consumer should normally use an owning
  module path such as `typhon_parser::parser::Parser`, not a crate-root member shortcut.
- Export only intended public API; keep implementation details private. Do not create compatibility
  root re-exports solely to preserve an old import path.
- Keep re-exports deterministic and alphabetized where semantic grouping does not matter. Document
  non-obvious facades and ownership boundaries.
- For third-party crates, use their documented public APIs; do not invent wrappers merely to force
  an upstream API into Typhon's module shape.

Explicit named re-exports make the public API contract and API changes visible in the facade. They
reduce accidental exposure of newly public implementation details and ambiguous exports. An
intentional member wildcard is an exhaustive-export contract, not an implicit substitute for API
review.

The blocking physical facade-depth rule is defined in
[structure and layout](rust-structure.md#physical-module-depth) and applies to compiler AST families
as well. File-length pressure calls for responsibility review or test extraction, not deeper
production nesting. Record existing deviations as policy debt and remediate them in separately
scoped, tested source changes. API restructuring requires explicit review.

Standard-library imports and other source-layout rules are defined in
[structure and layout](rust-structure.md#imports-lifetimes-and-construction).

## Errors and Safety

- Prefer `?` where it preserves error context; expose specific error types from libraries.
- Avoid `.unwrap()` and `.expect()` in production unless the invariant is local and documented.
- Minimize `unsafe`; document every unsafe block with `// SAFETY:` and public unsafe functions with
  a Rustdoc `## Safety` section.
- Keep ownership and lifetime assumptions explicit. Do not panic across FFI boundaries.
- Follow [documentation conventions](documentation.md#rust-code-documentation) for public APIs,
  including `## Errors` and `## Panics` where applicable.

## Placeholder Policy

Write complete implementations. Do not leave placeholder logic or incomplete TODO comments.

TODOs are allowed only for explicitly blocked future work with a clear blocker and expected
follow-up. Follow the blocking name restrictions in `clippy.toml` and the
[documentation conventions](documentation.md#placeholder-and-todo-policy). Test-double terminology
is covered by a separate [test naming rule](rust-testing.md#test-double-terminology).

## Validation

Run Cargo commands from the workspace root. Choose checks relevant to changed code:

```shell
cargo check --workspace
cargo test --workspace
```

Use `--package <name>` for targeted Cargo checks and formatting instead of workspace-wide flags.
With Just, use `just format::rust --check -p <name>` to check one package. See
[contributor commands](../../CONTRIBUTING.md#development-commands) for other checks.
Documentation-only policy changes do not establish compiler compliance.
