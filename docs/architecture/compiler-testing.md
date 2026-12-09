# Compiler Testing Architecture

This document defines Typhon's compiler pipeline testing architecture.

It defines stage isolation, fixture organization, diagnostic contracts, and validation expectations.

## Core Decision

Compiler-stage tests must isolate the stage they are testing. A stage-local test must not execute an
earlier compiler stage unless that execution is part of the stage's own public API boundary.

Full-pipeline behavior belongs only in a dedicated end-to-end tests-only crate.

## Current Coverage and Required Ownership

The current workspace has no dedicated end-to-end tests-only crate. Cross-stage suites remain in the
[MIR-builder tests](../../crates/typhon-mir-builder/tests/end_to_end.rs) and
[LLVM pipeline tests](../../crates/typhon-codegen-llvm/tests/pipeline_integration.rs). They stop at
MIR or LLVM IR rather than establishing linked native execution. A filename containing `end_to_end`
alone does not make a test full-pipeline: the
[LLVM backend suite](../../crates/typhon-codegen-llvm/tests/end_to_end.rs) starts with MIR fixtures.

Existing cross-stage suites are test-ownership debt, not a model for new stage-local tests. Preserve
and run their regression coverage during focused work; do not delete, disable, or weaken tests to
make isolation appear satisfied. Creating the dedicated crate and relocating coverage require
separately scoped, tested work and approval for the crate-boundary change. The ownership rule above
remains the required target.

## Stage Isolation

Each compiler-stage crate should test behavior through explicit fixtures, builders, canonical
serialized inputs, or stage-owned APIs.

Examples:

- Parser tests may parse source text because parsing is the parser's public boundary
- MIR-builder tests should prefer typed AST or semantic inputs rather than parsing source text
- Optimizer tests should operate on MIR fixtures, builders, or canonical MIR inputs
- Codegen tests should operate on MIR and target configuration rather than parser inputs;
  cross-stage coverage follows the dedicated end-to-end ownership rule above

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

The shared entry file routes modules and exports their members; provider definitions and helper
implementations live in the leaf files. Actual integration-test roots include the entry module with
`#[path = "fixtures/support.rs"] mod fixtures;`.

Do not put shared infrastructure in top-level `tests/fixtures.rs`: Cargo treats that file as an
independent integration-test executable even if it contains no test functions. Current top-level
fixture targets are source-layout debt requiring scoped, tested relocation. See
[Rust testing](../conventions/rust-testing.md#fixture-location) for location and Cargo discovery
details and the injection, qualified-attribute, and provider-naming policies. Ordinary helpers and
static input files are not automatically annotated fixtures.

New `mod.rs` files are not allowed. Follow
[Rust structure and layout](../conventions/rust-structure.md).

Typhon source inputs should usually live in static `*.ty` fixture files read by fixture providers or
test cases. Inline Typhon snippets are reserved for trivial token-level or expression-level cases
where a static file would obscure the test intent.

## Case-Based Tests

Use `rstest` for case-based compiler tests. Every case should have a descriptive case name:

```rust
#[case::should_parse_binary_expression]
```

Property tests and fuzz tests supplement named case-based tests. They do not replace named
test-driven expectations.

## Snapshots and Diagnostics

Snapshots are review artifacts.

- Snapshot updates require review notes
- Broad snapshot updates should be staged by compiler layer
- Mixed unrelated snapshot churn should be rejected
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

## Advisory Checks

Advisory reports expose isolation, naming, and snapshot-governance issues before they become hard
validation gates. The shell reports are non-enforcing, and matched stage-boundary bans are
downgraded to warnings. The dependency commands still enforce unrelated dependency policy; their
exit status is not an advisory-only result.

Run every advisory report from the workspace root:

```shell
cargo deny check --warn banned bans
bash tools/compiler-testing-advisory.sh all
```

Run individual reports when iterating on a focused change:

```shell
cargo deny check --warn banned bans
bash tools/compiler-testing-advisory.sh rstest-names
bash tools/compiler-testing-advisory.sh snapshot-churn
```

The `rstest` naming report defaults to parser tests. Inspect workspace-wide naming with:

```shell
bash tools/compiler-testing-advisory.sh rstest-names --scope workspace
```

### Stage Dependency Report

The stage dependency report uses `cargo-deny` bans in the default [`deny.toml`](../../deny.toml)
configuration.

Both the dependency check (`cargo deny check --warn banned`) and the focused stage report
(`cargo deny check --warn banned bans`) downgrade matched stage-boundary bans to warnings, so those
findings do not fail the command. Unrelated errors can still fail dependency validation.

The current graph has internal path dependencies without version requirements in publishable crates.
The wildcard policy reports these as errors even in the focused stage report. The full dependency
check also reports dependency advisories. These are separate refresh tasks, not invalid
configuration or a reason to suppress the findings.

The configuration models stage boundaries as denied internal crates with allowed wrapper crates. For
example, parser execution is allowed through parser-owned APIs and tooling composition, but a parser
dependency reported through analyzer, MIR-builder, optimizer, codegen, or runtime paths is a
stage-isolation warning.

`cargo-deny` is practical for dependency graph advisories, but it does not classify a matched edge
as a Cargo normal dependency, dev-dependency, or fixture-crate dependency in the report output.
Treat that distinction as a limitation of the tool. Future enforcement can add a manifest classifier
if maintainers decide the extra dependency-kind annotation is required.

### rstest Naming Report

The `rstest` naming report scans Rust test files for case attributes that are anonymous or too
generic. The default report focuses on parser tests under
[`../../crates/typhon-parser/tests/`](../../crates/typhon-parser/tests/).

Actionable cases should use descriptive names such as:

```rust
#[case::should_parse_nested_suite_at_eof]
```

Anonymous cases such as `#[case(...)]` and generic cases such as `#[case::case(...)]` remain
warnings in this script. The manual review policy requires named cases; the shell script's advisory
exit behavior is not evidence of blocking source-aware enforcement. Name quality remains a human
review concern beyond the naming-syntax requirement.

### Snapshot Churn Report

Parser snapshot tests in `crates/typhon-parser/tests/snapshots.rs` check AST outlines and
diagnostics against reviewed, tracked baselines. Follow the parser fixture governance when updating
them; keep automatic snapshot acceptance disabled during verification.

The advisory command lists discovered `.snap` and `.snap.new` files for manual review; it does not
filter for tracked files or calculate churn. If no snapshot files are available, it reports that
limitation. Automated enforcement of the following review requirements remains deferred:

- Broad snapshot churn by compiler layer.
- Missing review notes for snapshot updates.
- Mixed semantic, formatting-only, redaction-only, and fixture-schema changes.
- Unredacted nondeterministic values such as machine paths, temporary directories, addresses,
  timestamps, and generated artifact names.

## CI Rollout

CI enforcement rolls out in phases:

1. Advisory reports
2. Parser isolation and named `rstest` cases
3. Dependency-boundary checks
4. Snapshot review gates
5. End-to-end manifests
6. Performance baselines as non-correctness review signals
