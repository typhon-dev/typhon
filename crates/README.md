# Crates

This directory contains the Rust crates that implement the Typhon compiler, runtime, standard
library, command-line tools, REPL, and language server.

## Crate-Specific Context

Each crate README describes its current responsibilities, APIs, and limitations. Required local
structure and agent workflow are defined in scoped `AGENTS.md` files where applicable; shared
policies live in the conventions and architecture documents below.

The root [Cargo manifest](../Cargo.toml) owns workspace membership, package metadata, dependency
versions, and lint configuration. See
[contributor commands](../CONTRIBUTING.md#development-commands) for building and testing the
workspace or individual packages.

## Related Conventions

- [Rust conventions](../docs/conventions/rust.md)
- [Rust structure and layout](../docs/conventions/rust-structure.md)
- [Rust tests and fixtures](../docs/conventions/rust-testing.md)
- [Documentation conventions](../docs/conventions/documentation.md)
- [TOML conventions](../docs/conventions/toml.md)
- [Compiler stage boundaries](../docs/architecture/compiler-stage-boundaries.md)
- [AST node-family mirroring](../docs/conventions/compiler.md)
- [Compiler testing architecture](../docs/architecture/compiler-testing.md)
