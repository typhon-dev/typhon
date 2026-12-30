# 5. Compiler Integration Test Ownership

Date: 2026-12-29

## Status

Accepted. Supersedes only the dedicated tests-only crate requirement in
[TLDR 0003](0003-isolated-compiler-pipeline-testing.md#stage-isolation).

## Context

The compiler library owns the order in which stages run and when a diagnostic stops compilation. A
test that parses source, selects some declarations and invokes the builder directly can pass even
when the compiler rejects that source. A separate test package would need to duplicate orchestration
or depend on the same library it could test directly.

## Decision

Test source-to-artifact behavior through the public compilation request in
[`typhon-compiler`](../../crates/typhon-compiler/README.md). Test project selection, command-line
output and process status with the package that owns the executable. Test individual stages with
inputs at their public boundary, including constructed ASTs for lowerer behavior that is not yet
reachable through the compiler.

## Consequences

The library's integration tests exercise the same semantic checks as its callers. A lowerer test can
establish how a class or capture is represented without claiming that a program using it compiles.
IR verification is not native execution. The remaining
[testing requirements](../architecture/compiler-testing.md), including stage isolation, fixture and
snapshot rules, and end-to-end manifests, still apply.
