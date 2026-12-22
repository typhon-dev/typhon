# MIR Optimizer Crate Guidance

## Required SSA Layout

SSA construction is a cohesive production implementation leaf at `src/passes/ssa.rs`, under the
routing-only `src/passes.rs` facade. The SSA leaf owns construction orchestration, phi insertion,
and variable renaming, with no filesystem-backed production child modules.

Place SSA unit tests in `src/passes/tests.rs`, a crate-scoped `src/tests.rs`, or a focused
`src/tests/ssa.rs` leaf routed by `src/tests.rs`. Cover phi insertion, variable renaming, and SSA
construction without making implementation details public solely for test access.

Choose test scope and visibility using the
[unit-test organization rules](../../docs/conventions/rust-testing.md#unit-test-organization). For
[file-length limits](../../docs/conventions/rust-structure.md#file-length), review SSA
responsibilities or extract tests rather than nesting production modules.
