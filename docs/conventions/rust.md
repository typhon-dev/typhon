# Rust Conventions

Use this entry point for Rust source, Cargo manifests, and Rust tests. Read only the focused guide
needed for the change:

- [Structure and layout](rust-structure.md): source parsing, module documentation, routing files,
  facades, declaration and method ordering, imports, lifetimes, vectors, and whitespace.
- [Tests and fixtures](rust-testing.md): test placement, qualified attributes, described cases,
  fixture injection, and advisory review opportunities.
- [Compiler source conventions](compiler.md): node-family organization and generic stage traits.
- [Compiler testing architecture](../architecture/compiler-testing.md): stage isolation,
  diagnostics, snapshots, and end-to-end contracts.
- [Compiler stage boundaries](../architecture/compiler-stage-boundaries.md): ownership and
  dependency direction.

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

The authoritative settings are [rustfmt.toml](../../rustfmt.toml), [clippy.toml](../../clippy.toml),
and the root Cargo lint tables; do not maintain competing copies of their option lists here. Format
only with the pinned nightly:

```shell
cargo +nightly-2026-12-08 fmt --all -- --check
```

Builds, tests, and Clippy use the stable toolchain selected by
[rust-toolchain.toml](../../rust-toolchain.toml). See
[contributor setup](../../CONTRIBUTING.md#prerequisites) for the formatter installation and exact
compiler identity. Do not substitute stable rustfmt or silently remove unstable formatting options.

Workspace lints cover correctness, safety, documentation, naming, and selected item ordering. Clippy
currently orders enums, structs, and traits, not the complete custom module/callable policy. Its
configured 200-line function threshold is not the
[source-file length policy](rust-structure.md#file-length). The disallowed-name and
disallowed-method lists, including their rationales, live in `clippy.toml`.

Strict workspace lint debt remains. Run and report the actual result of:

```shell
cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings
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
[compiler testing report documentation](../architecture/compiler-testing.md#advisory-checks).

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
is a separate [advisory policy](rust-testing.md#test-double-terminology), not a blanket prohibition.

## Validation

Run Cargo commands from the workspace root. Choose checks relevant to changed code:

```shell
cargo check --workspace
cargo test --workspace
```

Use `--package <name>` for targeted checks and `--package <name>` instead of `--all` for targeted
formatting. See [CONTRIBUTING.md](../../CONTRIBUTING.md#development-commands) for the shared command
list and non-Rust checks. Documentation-only policy changes do not establish compiler compliance.
