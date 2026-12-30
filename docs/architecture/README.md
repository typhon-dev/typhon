# Architecture Documentation

This directory describes Typhon compiler architecture and cross-crate design rules.

## Documents

- Compiler or toolchain behavior: identify the
  [owning stage](compiler-stage-boundaries.md#pipeline-ownership) and follow the
  [coordination rules](compiler-stage-boundaries.md#coordination-rules) across crates.
- Crate ownership and dependency direction: check the
  [boundary rules](compiler-stage-boundaries.md#boundary-rules).
- Backend design rationale: see the
  [proposed MIR and LLVM decision](../tldr/0004-custom-mir-and-llvm-backend.md).
- Runtime ABI or generated code: check the
  [runtime and codegen boundary](compiler-stage-boundaries.md#runtime-and-codegen-boundary).
- Compiler tests, fixtures, diagnostics, and snapshots: follow
  [compiler testing architecture](compiler-testing.md) for stage isolation, end-to-end coverage, and
  CI rollout.
- AST family organization and generic stage traits: follow
  [compiler source conventions](../conventions/compiler.md).
- Syntax or semantics: update the relevant [language documentation](../language/README.md).

## Core Architecture Rules

- Keep compiler-stage ownership explicit
- Route behavior through the crate that owns that stage of the compiler pipeline
- Keep frontend, MIR, optimizer, codegen, runtime, CLI, REPL, and LSP boundaries clear
- Treat syntax, semantic, compiler-stage, CLI, and LSP behavior changes as user-visible behavior
- Update tests and language documentation when syntax or semantic behavior changes
