# MIR Optimizer Crate Guidance

Use [README.md](README.md) for current implementation context. This file defines the required local
structure alongside the shared [Rust conventions](../../docs/conventions/rust.md).

The required shape below is not a claim that the current source already conforms. Apply the
[existing-layout rules](../../docs/conventions/rust-structure.md#working-with-existing-layouts)
without expanding a focused change into an unrelated refactor.

## Required SSA Layout

SSA construction is a cohesive production implementation leaf at `src/passes/ssa.rs`, under the
routing-only `src/passes.rs` facade. The SSA leaf owns construction orchestration, phi insertion,
and variable renaming, with no filesystem-backed production child modules.

Place SSA unit tests in `src/passes/tests.rs`, a crate-scoped `src/tests.rs`, or a focused
`src/tests/ssa.rs` leaf routed by `src/tests.rs`. Select the scope that preserves meaningful
coverage and appropriate visibility. Tests cover phi insertion, variable renaming, and SSA
construction. Implementation details are not public API solely for test access.

Follow [unit-test organization](../../docs/conventions/rust-testing.md#unit-test-organization) for
test routing and [Rust structure and layout](../../docs/conventions/rust-structure.md#file-length)
for line limits. File-length pressure requires responsibility review or test extraction, not deeper
production facade layers.
