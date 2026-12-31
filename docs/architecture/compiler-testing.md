# Compiler Testing Architecture

This document defines Typhon's compiler pipeline testing architecture.

It defines stage isolation, fixture organization, diagnostic contracts, and validation expectations.

## Core Decision

Compiler-stage tests must isolate the stage they are testing. A stage-local test must not execute an
earlier compiler stage unless that execution is part of the stage's own public API boundary.

Source-driven pipeline tests belong to the compiler library, not individual stage crates. See
[TLDR 0005](../tldr/0005-compiler-integration-test-ownership.md).

## Current Coverage and Required Ownership

The [pipeline tests](../../crates/typhon-compiler/tests/pipeline.rs) use `Request::compile` to
exercise semantic analysis, MIR lowering, diagnostic propagation and LLVM IR generation. The
[logical operator tests](../../crates/typhon-compiler/tests/logical.rs) use the same API to check
diagnostics for skipped operands, short-circuit branches in MIR and operand selection in verified
LLVM IR at optimization levels 0 through 3.

Do not recreate stage sequencing in a test fixture. CLI tests own project discovery, file handling
and command behavior. The [native request suite](../../crates/typhon-compiler/tests/native.rs)
covers entry validation and object generation. The
[`typhon` suite](../../crates/typhon/tests/cli.rs) and
[`tyc` suite](../../crates/typhon-compiler/tests/tyc.rs) build in fresh directories, execute the
resulting binaries and check process status, output streams and artifact placement. Neither verified
IR nor a standalone link probe alone proves that a Typhon program runs.

The [MIR builder](../../crates/typhon-mir-builder/tests/) tests class and closure lowering from
constructed ASTs. The [LLVM backend suite](../../crates/typhon-codegen-llvm/tests/end_to_end.rs)
starts with MIR fixtures and stays in the backend despite its filename.

## Stage Isolation

Each compiler-stage crate should test behavior through explicit fixtures, builders, canonical
serialized inputs, or stage-owned APIs.

Examples:

- Parser tests may parse source text because parsing is the parser's public boundary
- MIR-builder tests should prefer typed AST or semantic inputs rather than parsing source text
- Optimizer tests should operate on MIR fixtures, builders, or canonical MIR inputs
- Codegen tests should operate on MIR and target configuration rather than parser inputs;
  cross-stage coverage follows the compiler ownership rule above

## Fixtures

A fixture is a named provider in the `rstest` and `pytest` sense. A fixture may construct input
data, load static files, provide a canonical renderer, define assertion helpers, or provide
property-test strategies.

Shared integration-test infrastructure belongs below the automatically discovered test roots:

```text
tests/fixtures/support.rs
tests/fixtures/<family>.rs
tests/fixtures/data/<case>.ty
```

The parser, lexer, and optimizer use a routing-only `tests/fixtures/support.rs`. Test roots can
include it with `#[path = "fixtures/support.rs"] mod fixtures;` or include a fixture leaf directly,
as in the [analyzer](../../crates/typhon-analyzer/tests/symbol_table.rs). Cargo treats a top-level
`tests/fixtures.rs` as an independent test executable, even if it contains no tests.

Tydi enforces [test and fixture conventions](../conventions/rust-testing.md) in the workspace lint
gate. All `tests.*` and `fixtures.*` findings block. Ordinary helpers and static input files are not
automatically annotated fixtures.

New `mod.rs` files are not allowed. Follow
[Rust structure and layout](../conventions/rust-structure.md).

Typhon source inputs should usually live in static `*.ty` fixture files read by fixture providers or
test cases. Inline Typhon snippets are reserved for trivial token-level or expression-level cases
where a static file would obscure the test intent.

## Case-Based Tests

Use `rstest` for case-based compiler tests. Follow the
[case description conventions](../conventions/rust-testing.md#test-placement-and-attributes).
Describe the behavior under test:

```rust
#[case::parses_binary_expression("a + b")]
```

Property tests and fuzz tests supplement named case-based tests. They do not replace named
test-driven expectations.

## Snapshots and Diagnostics

Parser snapshot tests in `crates/typhon-parser/tests/snapshots.rs` check AST outlines and
diagnostics against reviewed, tracked baselines. Follow the
[parser fixture governance](../../crates/typhon-parser/tests/fixtures/README.md#parser-snapshot-review-fields)
when updating them; keep automatic snapshot acceptance disabled during verification. Review snapshot
changes manually:

- Snapshot updates require review notes
- Broad snapshot updates should be staged by compiler layer
- Mixed unrelated snapshot churn should be rejected
- Separate semantic, formatting-only, redaction-only, and fixture-schema changes
- Redact nondeterministic values such as machine paths, addresses, timestamps, and generated names
- Canonical serialized fixtures require explicit schema versions and migration notes

Diagnostics are compatibility contracts across stage-local tests, CLI output, LSP payloads, and
end-to-end fixtures.

- Keep diagnostic codes stable unless a semantic change is explicitly reviewed
- Keep span semantics stable
- Separate human-rendered diagnostic snapshots from machine-readable diagnostic snapshots

## Generated Tests and Regressions

Proptest and fuzz failures must be shrunk to minimal counterexamples and promoted into named
`rstest` regressions or end-to-end fixtures before generators are changed to avoid the failure.

## End-to-End Manifests

Non-trivial end-to-end fixtures should use versioned manifests. Manifests declare fixture identity,
scenario category, target requirements, expected success or failure, expected diagnostics, emitted
artifacts, runtime requirements, redactions, and snapshot update scope.

## Performance Testing

Performance and scalability testing is separate from deterministic correctness testing. Benchmarks
use versioned fixture metadata, noise controls, and baseline tracking. Timing assertions should not
be part of deterministic correctness gates by default.

## Documentation Traceability

Syntax tests should cite grammar productions where available. Semantic tests should cite language
specification sections where available.

Syntax or semantic behavior changes require grammar or specification updates when existing
documentation is missing or stale.

## Stage Dependency Report

Run `just deps::check bans` from the workspace root for the focused report.

The stage dependency report uses `cargo-deny` bans in the default [`deny.toml`](../../deny.toml)
configuration.

`just deps::check` and `just deps::check bans` use `--warn banned`. Matched stage-boundary bans are
warnings, not a waiver of unrelated dependency policies. The
[unpublished workspace](../conventions/toml.md#cargo-workspace-manifests) uses internal path
dependencies without registry versions. The runtime is the only permitted consumer of
`typhon-stdlib`. That edge does not exist yet, so the report can flag its unused wrapper. Removing
the wrapper would ban the workspace member itself.

The configuration models stage boundaries as denied internal crates with allowed wrapper crates. For
example, parser execution is allowed through parser-owned APIs, tooling and the compiler, but a
parser dependency reported through analyzer, MIR-builder, optimizer, codegen, or runtime paths is a
stage-isolation warning.

`cargo-deny` is practical for dependency graph advisories, but it does not classify a matched edge
as a Cargo normal dependency, dev-dependency, or build dependency in the report output. Treat that
distinction as a limitation of the tool. Future enforcement can add a manifest classifier if
maintainers decide the extra dependency-kind annotation is required.

## CI Rollout

CI runs workspace tests and enforces the configured tydi rules, including checks for missing and
generic `rstest` case descriptions. The sequence below describes the intended scope, not a list of
active gates. Compiler isolation, snapshot review, and end-to-end coverage remain incomplete.

1. Stage dependency warnings
2. Parser isolation and descriptive `rstest` cases
3. Dependency-boundary checks
4. Snapshot review gates
5. End-to-end manifests
6. Performance baselines as non-correctness review signals
