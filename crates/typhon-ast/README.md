# typhon-ast

Abstract Syntax Tree (AST) definitions for the Typhon programming language.

This crate provides the core AST node types and visitor patterns used throughout the Typhon compiler
pipeline.

## Node Families

The AST represents source-level constructs, from individual literals to complete modules. Its main
node families are:

| Family                     | What it represents                                                                                              | Representative types                                                                        |
| -------------------------- | --------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------- |
| Modules and imports        | A source unit's statements and the syntax for importing names or modules.                                       | `Module`, `ImportStmt`, `FromImportStmt`                                                    |
| Declarations               | Definitions of functions, classes, variables, and type aliases, including their associated syntax.              | `FunctionDecl`, `AsyncFunctionDecl`, `ClassDecl`, `VariableDecl`, `TypeDecl`                |
| Expressions                | Value-producing syntax such as literals, operations, calls, collection displays, and comprehensions.            | `LiteralExpr`, `VariableExpr`, `BinaryOpExpr`, `CallExpr`, `ListComprehensionExpr`          |
| Statements                 | Execution and control-flow structure, including assignments, branching, loops, returns, and exception handling. | `AssignmentStmt`, `IfStmt`, `ForStmt`, `ReturnStmt`, `TryStmt`                              |
| Identifiers and parameters | Source names and parameter syntax, including annotations, defaults, and argument-passing modes.                 | `BasicIdent`, `ParameterIdent`                                                              |
| Patterns                   | The shapes, alternatives, and bindings used in structural pattern matching.                                     | `WildcardPattern`, `IdentifierPattern`, `SequencePattern`, `MappingPattern`, `ClassPattern` |
| Type annotations           | Source-level type syntax, not the analyzer's resolved semantic types.                                           | `CallableType`, `GenericType`, `LiteralType`, `TupleType`, `UnionType`                      |

These types describe the AST's vocabulary. A node definition does not by itself mean that parsing,
semantic analysis, or native compilation supports every corresponding construct.

## How Nodes Fit Together

The `Ast` arena owns node storage. Relationships between nodes use `NodeId` handles rather than
recursively owned child objects; each handle contains a slot index and generation counter. A
`Module`, for example, refers to its statements by ID, while a `FunctionDecl` refers to its
parameters, decorators, optional return annotation, and body statements in the same way.

A removed handle cannot access the next occupant of its slot. Removal clears the root if needed. Use
`Ast::get_parent` to follow a parent link: it validates both generations, while a node's stored
parent ID can refer to a removed node. `set_parent` rejects stale handles without changing the link.

Each stored `Node` combines a concrete payload with common metadata:

- `AnyNode` identifies the concrete node type and holds its data.
- `NodeKind` identifies the broad family, such as expression, declaration, or statement.
- Source spans associate syntax with locations for diagnostics, and optional parent IDs represent
  parent relationships.

Names use interned `SymbolId` values. The arena's interner maps those identifiers to their text;
these are name-storage handles, not resolved declarations or semantic symbol bindings.

## Traversal

`AstNode` describes a node's family and child IDs. `AstVisitor` provides traversal entry points, and
`VisitNode<NodeType>` supplies a handler for a concrete node type. This lets compiler stages express
node-specific operations while sharing the same AST representation.

## Related Documentation

- [Compiler stage boundaries](../../docs/architecture/compiler-stage-boundaries.md)
- [Compiler source conventions](../../docs/conventions/compiler.md)
