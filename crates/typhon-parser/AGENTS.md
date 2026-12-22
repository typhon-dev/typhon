# Parser Crate Guidance

## Required Source Layout

Syntax families are owning modules directly under `src/`, such as `src/declarations.rs`,
`src/expressions.rs`, and `src/statements.rs`. Each family has a routing-only facade and private
implementation leaves in its same-named directory, such as `src/expressions/operators.rs`.

Parser state and the typed `Parse` API have a dedicated top-level owning module. Parser context,
diagnostics, and shared helpers are separate top-level responsibilities alongside the syntax
families. The crate root declares owning modules, and public APIs use module-qualified paths.

Mirror AST families in the
[flat layout](../../docs/conventions/rust-structure.md#physical-module-depth). Apply the
[generic stage trait rules](../../docs/conventions/compiler.md#generic-stage-traits).

## Behavior and Verification

- Treat the typed `Parse` API, Pratt precedence and associativity, AST shape, and diagnostic spans
  as contracts when modifying parsing.
- Source/AST/source round-tripping is a future formatter goal, not an established parser guarantee.
  AST outline snapshots and `Display` implementations do not establish that contract; formatter
  integration must define and test it explicitly.
- Keep parser implementation details behind the parser crate's public APIs; consumers compose stages
  rather than duplicate parsing logic.
- Keep tests stage-local. For fixtures, serialized inputs, snapshots, or regressions from property
  tests or fuzzing, follow [parser fixture governance](tests/fixtures/README.md).
- Run `just test::package typhon-parser` from the workspace root for parser changes. If public
  imports change, also check affected consumers using the
  [targeted Just workflows](../../CONTRIBUTING.md#optional-just-workflows).
