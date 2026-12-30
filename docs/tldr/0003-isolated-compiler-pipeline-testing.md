# 3. Isolated Compiler Pipeline Testing

Date: 2026-08-15

## Status

Accepted. [TLDR 0005](0005-compiler-integration-test-ownership.md) supersedes only the requirement
for a dedicated tests-only crate. The original decision is preserved below.

## Context

Typhon is a multi-crate compiler pipeline implemented in Rust. The pipeline includes source
management, lexer/tokenizer, parser, AST, analyzer, HIR or typed IR, MIR, MIR builder, MIR
optimizer, LLVM code generation, runtime, CLI, REPL, LSP, and future E2E test orchestration.

The compiler needs comprehensive tests, but stage-local tests can become fragile if they execute
upstream compiler stages. For example, MIR-builder tests that parse source text are actually testing
parser, analyzer, and lowering behavior together. That coupling makes failures harder to diagnose,
slows iteration, and hides stage-boundary violations.

The project also needs consistent expectations for rstest naming, snapshots, diagnostics, property
testing, fixtures, generated-failure promotion, performance testing, and CI rollout.

The durable strategy and conventions are documented in:

- [Compiler testing architecture](../architecture/compiler-testing.md)
- [Compiler stage boundaries](../architecture/compiler-stage-boundaries.md)
- [Rust and test conventions](../conventions/rust.md)

## Decision

We will adopt an isolated compiler pipeline testing strategy with the following rules.

### Stage Isolation

Each compiler-stage crate will test its own behavior through explicit fixture providers, builders,
canonical serialized inputs, or stage-owned APIs. A stage-local test must not execute an earlier
compiler stage unless that execution is part of the stage's own public API boundary.

Full-pipeline behavior belongs only in a dedicated E2E tests-only crate.

### First Implementation Slice

The first implementation slice will prove the strategy through parser isolation and the final
end-of-file dedent regression. Parser-local tests will cover files ending immediately after one
indented suite and after nested indented suites.

This parser slice comes before broad fixture crates, dependency-boundary enforcement, E2E manifests,
or performance baselines.

### `rstest`-Centered Case Testing

Case-based tests will use `rstest` almost exclusively. Every rstest case must have a descriptive
case name such as `#[case::should_parse_as_binary_expr]`.

Property tests and fuzz tests supplement named case-based tests. They do not replace named TDD
expectations.

### Fixtures and Test Inputs

Fixture means a named provider in the rstest and pytest sense. A fixture may construct input data,
load static files, provide a canonical renderer, define assertion helpers, or provide proptest
strategies.

Stage crates should use `tests/fixtures.rs` plus grouped files under `tests/fixtures/`, using Rust
2018+ module grouping and avoiding new `mod.rs` files.

Typhon source inputs should usually live in static `*.ty` fixture files that fixture providers or
test cases read as inputs. Rust test files should avoid embedding inline Typhon programs. Inline
Typhon snippets are reserved for trivial token-level or expression-level cases where a static file
would obscure the test intent.

Existing tests may be removed and rewritten when a clean replacement better aligns with the accepted
strategy than incremental reshaping.

### Fixtures, Snapshots, and Diagnostics

Canonical serialized fixtures require explicit schema versions and migration notes when schemas
change.

Snapshots are review artifacts. Snapshot updates require review notes, must classify the change, and
should be staged by compiler layer. Mixed unrelated snapshot churn should be rejected.

Diagnostics are a compatibility contract across stage-local tests, CLI output, LSP payloads, and E2E
fixtures. Diagnostic codes and span semantics must remain stable unless a semantic change is
explicitly reviewed. Human-rendered diagnostic snapshots and machine-readable diagnostic snapshots
should be separate.

### Generated Tests and Regressions

Proptest and fuzz failures must be shrunk to minimal counterexamples and promoted into named rstest
regressions or E2E fixtures before generators are changed to avoid the failure.

### E2E Manifests

Non-trivial E2E fixtures should use versioned manifests. Manifests declare fixture identity,
scenario category, target requirements, expected success or failure, expected diagnostics, emitted
artifacts, runtime requirements, redactions, and snapshot update scope.

### Performance Testing

Performance and scalability testing is a separate track from correctness testing. Benchmarks use
versioned fixture metadata, noise controls, and baseline tracking. Timing assertions should not be
part of deterministic correctness gates by default.

### Documentation Traceability

Syntax tests should cite grammar productions where available. Semantic tests should cite language
specification sections where available. Syntax or semantic behavior changes require grammar or
specification updates when existing documentation is missing or stale.

### CI Rollout

CI enforcement will roll out in phases:

1. Advisory reports
2. Parser isolation and named rstest cases
3. Dependency-boundary checks
4. Snapshot review gates
5. E2E manifests
6. Performance baselines as non-correctness review signals

## Consequences

### Positive Consequences

- Stage failures become easier to localize because tests do not accidentally execute earlier stages
- Parser, analyzer, MIR builder, optimizer, and codegen tests can evolve independently
- Rstest case names make expectations readable and delegable
- Static Typhon fixture files make source inputs inspectable outside Rust code
- Snapshot review becomes more intentional and less prone to rubber-stamping broad churn
- Diagnostic compatibility improves across CLI, LSP, stage-local tests, and E2E tests
- Generated test failures become durable regressions instead of disappearing into generator changes
- E2E tests become declarative and reviewable through manifests
- Performance work becomes visible without destabilizing correctness gates
- Syntax and semantic tests remain connected to grammar and specification documents

### Negative Consequences

- Some existing tests may need to be removed and rewritten instead of incrementally patched
- Fixture providers, schema versions, manifests, and review notes add process overhead
- Static Typhon fixture files may create more files than inline Rust string snippets
- Mechanical dependency-boundary checks require new tooling and maintenance
- Snapshot review discipline requires sustained reviewer attention
- E2E coverage arrives later than parser-local coverage because isolation comes first

### Neutral Consequences

- The first implementation slice intentionally focuses on parser EOF dedent behavior rather than the
  entire pipeline
- CI enforcement starts advisory and becomes required in phases
- Full-pipeline tests remain allowed, but only in the dedicated E2E tests-only crate
- Inline Typhon source remains available for trivial token-level or expression-level tests when it
  is clearer than a separate fixture file
