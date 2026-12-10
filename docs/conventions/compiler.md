# Compiler Source Conventions

Use this guide for node-family organization and generic stage operations in implementations that own
AST-node behavior. These are source conventions; compiler-stage ownership and dependency direction
are defined in the [stage boundaries](../architecture/compiler-stage-boundaries.md).

## Requirement

Implementations that define, parse, analyze, lower, or structurally traverse AST node families must
organize that node-specific logic by the same conceptual families as `typhon-ast`. This covers AST
definitions and the node-family implementations in parser, analyzer, and MIR-builder crates, plus
any other component that owns an AST-family operation.

Incidental AST use does not impose family-based organization on an entire crate. CLI, REPL, LSP, or
compiler coordination that passes AST handles or invokes stage APIs should be organized by its own
responsibilities, not by syntax families. Arena storage, session management, and diagnostic
presentation likewise have their own responsibilities. Tooling must still delegate language
semantics to the owning stage rather than duplicate node-specific compiler behavior.

`typhon-ast` is the source of truth for node families. Parser modules, analyzer passes, MIR lowering
modules, and related compiler-stage code must preserve that family correspondence within the
[flat physical layout](#physical-layout). Mirroring does not require identical container-module
paths across crates.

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
- Document justified deviations in conceptual family correspondence in the scoped crate
  instructions; they do not waive the physical module-depth rule

## Physical Layout

AST-family organization must satisfy the blocking
[Rust facade-depth policy](rust-structure.md#physical-module-depth). Put owning families directly
under `src/`, with focused implementation leaves under their family directories. For example,
`src/expressions.rs` may route `src/expressions/operators.rs`; an extra `nodes/` or `parser/`
container above that family is unnecessary.

Keep declaration, expression, pattern, statement, and type responsibilities recognizable across
compiler stages without retaining extra wrapper namespaces. File-length pressure requires
responsibility review or test extraction, not another production facade layer. Follow the owning
crate's target layout and the
[library-root and facade export rules](rust.md#module-export-and-import-conventions). Source-layout
changes must update consumers and be tested as a coherent refactor.

## Generic Stage Traits

Within the node-family implementations covered by this guide, strongly prefer a generic trait when
an operation would otherwise become a set of specialized methods with similar or identical
signatures. Merely invoking a stage API does not require an orchestration trait or node-family
implementation in the caller.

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
