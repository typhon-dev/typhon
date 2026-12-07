# Crates

This directory contains the Rust crates that implement the Typhon compiler, runtime, standard
library, command-line tools, REPL, and language server.

## Workspace Rules

- Run broad Cargo commands from the workspace root
- Use `--package <crate name>` for targeted Cargo commands
- Keep every crate on Rust 2024 through workspace package metadata
- Inherit workspace lints with `lints.workspace = true`
- Use workspace dependencies from the root [`Cargo.toml`](../Cargo.toml)
- Do not introduce dependency cycles between crates

## Architecture Rules

- Follow [compiler stage boundaries](../docs/architecture/compiler-stage-boundaries.md) for crate
  ownership and dependency direction
- Follow [AST node-family mirroring](../docs/architecture/ast-node-family-mirroring.md) for crates
  that consume `typhon-ast` nodes
- Keep parser, analyzer, MIR, optimizer, codegen, runtime, CLI, REPL, and LSP behavior aligned with
  language semantics
- Update tests and documentation when compiler-stage behavior changes

## Crate-Specific Context

Each crate README owns local context and invariants for that crate. Crates without additional local
rules follow this file and the shared conventions.

## Related Conventions

- [Rust conventions](../docs/conventions/rust.md)
- [Documentation conventions](../docs/conventions/documentation.md)
- [TOML conventions](../docs/conventions/toml.md)
- [Compiler testing architecture](../docs/architecture/compiler-testing.md)
