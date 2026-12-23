# AST Crate Guidance

## Required Source Layout

AST node families are owning modules directly under `src/`, such as `src/declarations.rs`,
`src/expressions.rs`, and `src/statements.rs`. Each family has a routing-only facade and private
implementation leaves in its same-named directory, such as `src/expressions/operators.rs`.

Arena storage, interned names, and traversal are separate top-level responsibilities alongside the
node families. The crate root declares owning modules; consumers access public members through
module-qualified paths. Family facades expose their intended members rather than module namespaces.

Keep families within the
[module depth limit](../../docs/conventions/rust-structure.md#physical-module-depth). When families
change, maintain [node-family correspondence](../../docs/conventions/compiler.md) across compiler
stages.
