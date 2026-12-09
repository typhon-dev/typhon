# Parser Crate Guidance

Use [README.md](README.md) for current implementation context. This file defines the required local
structure alongside the shared [Rust conventions](../../docs/conventions/rust.md).

The required shape below is not a claim that the current source already conforms. Apply the
[existing-layout rules](../../docs/conventions/rust-structure.md#working-with-existing-layouts)
without expanding a focused change into an unrelated refactor.

## Required Source Layout

Syntax families are owning modules directly under `src/`, such as `src/declarations.rs`,
`src/expressions.rs`, and `src/statements.rs`. Each family has a routing-only facade and private
implementation leaves in its same-named directory, such as `src/expressions/operators.rs`.

Parser state and the typed `Parse` API have a dedicated top-level owning module. Parser context,
diagnostics, and shared helpers are separate top-level responsibilities alongside the syntax
families. The crate root declares owning modules, and public APIs use module-qualified paths.

Follow [Rust structure and layout](../../docs/conventions/rust-structure.md#physical-module-depth)
and [AST node-family mirroring](../../docs/conventions/compiler.md), including its
generic-stage-trait rules. Corresponding AST and parser families use the same conceptual grouping
within the flat production layout.

## Behavior and Verification

- Treat the typed `Parse` API, Pratt precedence and associativity, AST shape, and diagnostic spans
  as contracts when modifying parsing.
- Source/AST/source round-tripping is a future formatter goal, not an established parser guarantee.
  AST outline snapshots and `Display` implementations do not establish that contract; formatter
  integration must define and test it explicitly.
- Keep parser implementation details behind the parser crate's public APIs; consumers compose stages
  rather than duplicate parsing logic.
- Follow [fixture layout](tests/fixtures/README.md#fixture-layout) and
  [input hygiene](tests/fixtures/README.md#fixture-hygiene-checklist) for parser fixtures. Keep
  tests stage-local.
- For canonical serialized fixtures, read the
  [schema requirements](tests/fixtures/README.md#canonical-serialized-parser-fixtures); for snapshot
  changes, read the [review fields](tests/fixtures/README.md#parser-snapshot-review-fields).
- For property-test or fuzz failures, follow the
  [regression-promotion rule](tests/fixtures/README.md#generated-failure-promotion-rule).
- Run `cargo test --package typhon-parser` from the workspace root for parser changes. Public import
  changes also require checking affected consumers; use the root verification guidance for the
  broader checks.
