# Architecture Documentation

This directory describes Typhon compiler architecture and cross-crate design rules.

Use these documents for changes that affect crate ownership, compiler-stage boundaries, AST-family
organization, compiler testing architecture, or user-visible language and toolchain behavior.

## Documents

- [Compiler Stage Boundaries](compiler-stage-boundaries.md): crate ownership, dependency direction,
  and behavior-change coordination
- [AST Node-Family Mirroring](ast-node-family-mirroring.md): strict source-tree mirroring
  requirements for crates that consume `typhon-ast` nodes
- [Compiler Testing Architecture](compiler-testing.md): stage-isolated testing, fixtures,
  diagnostics, snapshots, and CI rollout expectations

## Core Architecture Rules

- Keep compiler-stage ownership explicit
- Route behavior through the crate that owns that stage of the compiler pipeline
- Keep frontend, MIR, optimizer, codegen, runtime, CLI, REPL, and LSP boundaries clear
- Treat syntax, semantic, compiler-stage, CLI, and LSP behavior changes as user-visible behavior
- Update tests and language documentation when syntax or semantic behavior changes
