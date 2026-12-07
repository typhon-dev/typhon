# AST Node-Family Mirroring

This document defines a strict Typhon architecture requirement for crates that consume `typhon-ast`
nodes.

## Requirement

Crates that consume `typhon-ast` and its nodes must mirror the crate structure of `typhon-ast` for
node-family organization.

`typhon-ast` is the source of truth for node families. Parser modules, analyzer passes, MIR lowering
modules, and related compiler-stage code must follow the same conceptual shape unless an
architectural exception is documented.

## Node Families

Current and expected node-family groupings include:

- Declarations
- Expressions
- Modules
- Patterns
- Statements
- Types

When a new AST node family is added or reorganized, update corresponding parser, analyzer, and
MIR-builder structure in the same conceptual shape.

## Rationale

Mirroring node families keeps the compiler pipeline navigable. A contributor working on a language
construct should be able to move from AST definition, to parser, to analyzer, to MIR lowering
without searching through unrelated catch-all files.

This pattern also makes ownership clear:

- `typhon-ast` defines the data model
- `typhon-parser` parses grammar productions into AST nodes
- `typhon-analyzer` applies semantic passes over AST families
- `typhon-mir-builder` lowers typed AST families into MIR

## Rules

- Mirror `typhon-ast` node-family structure in parser modules
- Mirror `typhon-ast` node-family structure in analyzer passes and helpers
- Mirror `typhon-ast` node-family structure in MIR-builder lowering modules
- Avoid catch-all files that mix unrelated node families after a mirrored structure exists
- Prefer one focused module per node family or operation within a family
- Keep grammar-production implementations close to the AST node family they parse
- Document exceptions in the local README for the crate or directory

## Generic Stage Traits

Any crate or compiler stage that consumes the AST node model should strongly prefer a generic trait
when an operation would otherwise become a set of specialized methods with similar or identical
signatures.

Use this pattern for operations shaped like `<action>_<node_type>()`, such as parsing, lowering,
checking, collecting, or validating AST node families. The generic trait should express the action,
and each node type or node family should provide its own implementation.

Existing examples include the `Parse` trait in `typhon-parser` and the `Lower` trait in
`typhon-mir-builder`.

Rules:

- Prefer a generic trait over specialized methods such as `parse_binary_expr`, `parse_return_stmt`,
  `lower_binary_expr`, or `lower_return_stmt`
- Keep trait implementations near the AST node family or compiler-stage family they handle
- Use focused helper methods only when behavior is shared across trait implementations
- Avoid compatibility shims that preserve old specialized method names unless a transition plan
  explicitly requires them
- Update call sites to use the generic trait path during refactors

## Examples

A parser expression family should live under expression-focused parser modules rather than a general
parser catch-all file.

A MIR-builder statement lowering change should live under statement-focused lowering modules rather
than an unrelated lowering utility file.

An analyzer pass that handles declarations should keep declaration-specific behavior in a
declaration module or clearly named declaration pass.
