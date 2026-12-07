# Language Documentation

This directory contains durable documentation for Typhon syntax and semantics.

## Ownership

- [`SPECIFICATION.md`](SPECIFICATION.md) defines language behavior
- [`GRAMMAR.md`](GRAMMAR.md) defines syntax and grammar
- Parser, analyzer, MIR, MIR-builder, optimizer, codegen, runtime, CLI, REPL, and LSP changes can
  all affect this documentation

## Local Invariants

- Syntax changes must update grammar docs, parser tests, and examples or fixtures that demonstrate
  the changed syntax
- Semantic changes must update specification docs and compiler-stage tests together
- Keep grammar notation consistent within [`GRAMMAR.md`](GRAMMAR.md)
- Keep examples complete and avoid placeholder snippets
- Prefer examples that demonstrate one language feature or workflow at a time
- Use names and structure that align with the language specification

## Typhon Source Style

Typhon source examples use Python-like style with four-space indentation. Formatter goals use an
88-character line length inspired by Black, and formatter behavior should preserve semantics through
parser and AST round trips.

## Tooling Documentation Goals

- CLI examples should demonstrate Cargo-style subcommands and avoid project setup boilerplate
- Lint examples should include unused variables, unreachable code, type mismatches, complexity,
  naming convention issues, and missing docstrings
- Documentation generation examples should show Python-style docstrings, type signatures from
  annotations, and examples from docstrings

## Related Documentation

- [Documentation conventions](../conventions/documentation.md)
- [Diagram conventions](../conventions/diagrams.md)
- [Compiler stage boundaries](../architecture/compiler-stage-boundaries.md)
