# Compiler Stage Boundaries

This document defines crate ownership, dependency boundaries, and coordination rules for Typhon's
compiler pipeline.

## Pipeline Ownership

| Crate                  | Ownership                                                                                      |
| ---------------------- | ---------------------------------------------------------------------------------------------- |
| `typhon-analyzer`      | Symbols, type environment, name resolution, type checking, inference, and semantic validation. |
| `typhon-ast`           | Abstract syntax tree data model and node-family organization.                                  |
| `typhon`               | Command-line orchestration and toolchain user experience, not compiler semantics.              |
| `typhon-codegen-llvm`  | LLVM code generation, `inkwell` integration, and target codegen concerns.                      |
| `typhon-compiler`      | Single-module compilation requests, stage sequencing, stopping points, and diagnostics.        |
| `typhon-lexer`         | Lexical analysis, token production, and lexer diagnostics.                                     |
| `typhon-lsp`           | Language Server Protocol integration using parser and analyzer semantics.                      |
| `typhon-mir`           | Mid-level intermediate representation data model and invariants.                               |
| `typhon-mir-builder`   | Typed AST to MIR lowering.                                                                     |
| `typhon-mir-optimizer` | MIR optimization passes that preserve MIR invariants and language semantics.                   |
| `typhon-parser`        | Parsing, syntax diagnostics, and parser-facing public APIs.                                    |
| `typhon-repl`          | Interactive read-eval-print loop behavior and session orchestration.                           |
| `typhon-runtime`       | Runtime support and exported ABI contracts used by generated programs.                         |
| `typhon-source`        | Source files, spans, positions, and source-manager infrastructure.                             |
| `typhon-stdlib`        | Standard library surface and runtime-visible library behavior.                                 |

The [compiler integration tests](../../crates/typhon-compiler/tests/pipeline.rs) exercise the
compiler library through its public API. Keep individual stage tests isolated from earlier stages;
see [test ownership](compiler-testing.md#current-coverage-and-required-ownership).

## Container Diagram

```mermaid
C4Container
  title Typhon Compiler Stage Boundaries
  UpdateLayoutConfig($c4ShapeInRow="4", $c4BoundaryInRow="2")

  Container_Boundary(frontend, "Frontend") {
    Container(source, "Source management", "typhon-source", "Files, spans, positions")
    Container(tokens, "Tokens", "typhon-lexer", "Token production")
    Container(syntax, "Syntax", "typhon-parser", "Parsing and diagnostics")
    Container(ast, "AST node model", "typhon-ast", "Node families")
  }

  Container_Boundary(semantic_stage, "Semantic Stage") {
    Container(semantics, "Semantic analysis", "typhon-analyzer", "Names, types, validation")
  }

  Container_Boundary(mir_stage, "MIR Stage") {
    Container(lowering, "Typed lowering", "typhon-mir-builder", "AST to MIR")
    Container(mir_model, "MIR model", "typhon-mir", "MIR invariants")
    Container(optimization, "MIR optimization", "typhon-mir-optimizer", "Optimization passes")
  }

  Container_Boundary(backend_stage, "Backend and Runtime") {
    Container(llvm, "LLVM backend", "typhon-codegen-llvm", "Native code generation")
    Container(runtime, "Runtime ABI", "typhon-runtime", "Generated-code contracts")
    Container(stdlib, "Standard library", "typhon-stdlib", "Runtime-visible behavior")
  }

  Container_Boundary(tooling, "Tools") {
    Container(compiler, "Compiler library", "typhon-compiler", "Single-module compilation and diagnostics")
    Container(tyc, "Direct compiler", "tyc", "One explicit source file")
    Container(cli, "CLI", "typhon", "Toolchain orchestration")
    Container(repl, "REPL", "typhon-repl", "Interactive sessions")
    Container(lsp, "LSP", "typhon-lsp", "Editor integration")
  }

  Rel(source, tokens, "source")
  Rel(tokens, syntax, "tokens")
  Rel(syntax, ast, "AST")
  Rel(ast, semantics, "node model")
  Rel(semantics, lowering, "typed context")
  Rel(lowering, mir_model, "MIR")
  Rel(mir_model, optimization, "validated MIR")
  Rel(optimization, llvm, "optimized MIR")
  Rel(runtime, llvm, "ABI")
  Rel(stdlib, runtime, "library behavior")
  Rel(cli, compiler, "requests validation, IR or a native object")
  Rel(tyc, compiler, "requests validation, IR or a native object")
  Rel(compiler, syntax, "parses source")
  Rel(compiler, semantics, "validates the module")
  Rel(compiler, lowering, "supplies analysis results")
  Rel(compiler, optimization, "requests optional passes")
  Rel(compiler, llvm, "requests verified IR or object code")
  Rel(lsp, semantics, "reuses")
  Rel(repl, cli, "delegates")
```

`typhon` owns project discovery. `tyc` accepts one explicit file. Both binaries choose output paths,
terminal color, streams and exit codes. The
[compiler library](../../crates/typhon-compiler/README.md) coordinates public stage APIs and
provides a shared renderer and explicit artifact publication. Compilation itself returns structured
diagnostics and in-memory results. The backend links native objects on request. Neither the
coordinator nor tooling should own language semantics that belong to parser, analyzer, MIR,
optimizer, codegen, runtime, or standard library crates.

## Boundary Rules

- Keep parser implementation details out of analyzer, runtime, CLI, and LSP logic except through
  public parser APIs
- Keep LLVM and `inkwell` details inside codegen-specific crates
- Keep runtime concerns out of frontend compiler crates unless a public runtime interface requires
  coordination
- Route language behavior through the owning compiler stage instead of duplicating semantics in CLI
  or LSP code
- Treat parser, analyzer, MIR, MIR-builder, optimizer, codegen, runtime, CLI, and LSP behavior
  changes as language or toolchain behavior changes when they affect user-visible results
- Update tests and language documentation together when syntax or semantic behavior changes

## Coordination Rules

When a change crosses crate boundaries:

1. Identify the crate that owns the behavior
2. Change the owning crate first
3. Update downstream consumers through public APIs
4. Add or update tests at the owning stage
5. Add integration or end-to-end coverage only when the behavior crosses stage boundaries
6. Update language documentation when syntax or semantics change

## Runtime and Codegen Boundary

The backend chooses representations from the program's types and behavior, not the output format.
Prefer statically known native layouts. Use boxing, type erasure or runtime dispatch when language
semantics or interoperability require them. A pointer to a known layout need not imply dynamic
dispatch. Preserve function signatures across optimization levels and keep platform entry wrapping
separate from the representation of language values.

Runtime ABI functions are public contracts for generated code. Runtime changes that affect generated
code must be coordinated with `typhon-codegen-llvm` and validated through codegen or runtime
integration tests.

Codegen input should be MIR plus explicit target or codegen configuration. LLVM-specific assumptions
should not leak into MIR, parser, analyzer, CLI, or LSP crates.
