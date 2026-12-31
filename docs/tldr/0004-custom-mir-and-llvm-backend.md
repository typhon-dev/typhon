# 4. Keep a Typhon-owned MIR before LLVM code generation

Date: 2026-12-29

## Status

Proposed

## Context

[TLDR 1](0001-typhon-programming-language.md) calls for native compilation with LLVM. It does not
specify where the compiler should translate source constructs into control flow. The current
compiler lowers the abstract syntax tree (AST) into a mid-level intermediate representation (MIR)
before emitting LLVM IR.

Translating the AST directly to LLVM IR would remove a representation and its maintenance cost. It
would also put language decisions next to target-specific ones. For example, lowering an `if`
requires deciding which expressions run on each path. Choosing LLVM instructions for those paths is
a separate problem. A test of the first decision should not require an installed LLVM toolchain.

## Decision

Keep [Typhon MIR](../../crates/typhon-mir/README.md) as the boundary between the language frontend
and the initial ahead-of-time (AOT) native backend. Apply the existing
[stage boundaries](../architecture/compiler-stage-boundaries.md) as follows:

- The analyzer resolves names and checks types. The MIR builder translates source evaluation order,
  control flow and data operations into typed instructions and basic blocks.
- The MIR crate defines the representation and its invariants. The optimizer owns transformations
  that depend on Typhon semantics. Each transformation must state and preserve its input
  assumptions; code generation must not depend on an optional optimization to make a program
  correct.
- The LLVM backend translates supported MIR into LLVM IR and handles target-specific object
  emission. Leave machine-level optimization and instruction selection to LLVM. The backend and
  runtime must agree on the calling convention, value representation and ownership of every runtime
  call.

Do not introduce another IR solely to mirror another compiler. Reconsider a separate typed,
high-level representation if multiple consumers repeatedly reconstruct the same source-level facts
after analysis. Consider a lower-level representation if multiple backends need the same layout or
calling convention transformations. In either case, identify the new invariants and consumers first.

## Consequences

Lowering tests can inspect control flow without linking LLVM, and backend tests can start with MIR
without running a parser. The cost is another set of types, validators and translations to maintain.
A new operation needs both a defined MIR meaning and either backend support or a diagnostic.

This proposal does not assert that today's pipeline satisfies those contracts:

- [SSA construction](../../crates/typhon-mir-optimizer/README.md#current-behavior) is incomplete.
  Distinct instruction IDs do not make mutable locals single-assignment.
- [LLVM verification](../../crates/typhon-codegen-llvm/src/compilation.rs) checks the generated
  module, not its agreement with the
  [C runtime definitions](../../crates/typhon-runtime/README.md#native-runtime-compatibility). The
  current signatures disagree. A successful link would not resolve that mismatch.
- The [CLI](../../crates/typhon/README.md#current-state) can link a standalone entry returning an
  integer constant or `None` without the runtime. This does not establish runtime compatibility. The
  [compiler](../../crates/typhon-compiler/README.md) shares semantic validation between `check` and
  `build`.
