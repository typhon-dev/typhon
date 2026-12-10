# AST Crate Guidance

Use [README.md](README.md) for current implementation context. This file defines the required local
structure alongside the shared [Rust conventions](../../docs/conventions/rust.md).

The required shape below is not a claim that the current source already conforms. Apply the
[existing-layout rules](../../docs/conventions/rust-structure.md#working-with-existing-layouts)
without expanding a focused change into an unrelated refactor.

## Required Source Layout

AST node families are owning modules directly under `src/`, such as `src/declarations.rs`,
`src/expressions.rs`, and `src/statements.rs`. Each family has a routing-only facade and private
implementation leaves in its same-named directory, such as `src/expressions/operators.rs`.

Arena storage, interned names, and traversal are separate top-level responsibilities alongside the
node families. The crate root declares owning modules; consumers access public members through
module-qualified paths. Family facades expose their intended members rather than module namespaces.

Production implementation leaves have no further filesystem-backed facade layers. Follow
[Rust structure and layout](../../docs/conventions/rust-structure.md#physical-module-depth) and
[AST node-family mirroring](../../docs/conventions/compiler.md) for responsibility boundaries and
matching compiler-stage organization.
