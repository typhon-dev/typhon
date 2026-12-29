# Parser Fixture Governance

This directory owns parser-local fixture providers and static Typhon source fixtures for
`typhon-parser` integration tests.

For parser fixtures, follow the [fixture layout](#fixture-layout) and
[hygiene checklist](#fixture-hygiene-checklist). For specific changes:

- Typhon source inputs: choose between
  [static files and inline snippets](#static-source-input-rule).
- Canonical serialized fixtures: follow the
  [schema requirements](#canonical-serialized-parser-fixtures).
- Snapshot changes: include the [review fields](#parser-snapshot-review-fields).
- Property-test or fuzz failures: follow the
  [regression promotion rule](#generated-failure-promotion-rule).

## Fixture Layout

- Define parser fixture providers in grouped leaf files under `tests/fixtures/`. Use a shared entry
  file below that directory, such as `support.rs`, only for module routing and member re-exports.
- Do not create top-level `tests/fixtures.rs`; Cargo discovers it as a separate integration-test
  executable. Tests can include the shared entry with
  `#[path = "fixtures/support.rs"] mod fixtures;`.
- Keep parser Typhon source inputs under `tests/fixtures/data/<family>/` as static `*.ty` files.
- Name fixture files after the parser behavior they cover, not after bugs, issues, or downstream
  compiler stages.
- Prefer one minimized fixture per syntax behavior when a fixture would otherwise exercise unrelated
  parser paths.
- Keep parser tests parser-local; do not involve analyzer, MIR builder, optimizer, codegen, runtime,
  CLI full-pipeline behavior, or E2E behavior.

Follow [Rust test and fixture conventions](../../../../docs/conventions/rust-testing.md) for
qualified attributes, fixture injection, and provider names. The shared entry file is
[`support.rs`](support.rs), which routes to the parser constructor and static-source providers.
Expression-only tests include the parser provider directly so unused source support does not need
lint suppressions. The advisory scripts do not mechanically enforce all review requirements.

## Fixture Hygiene Checklist

Before adding or updating a static parser fixture, confirm that it is:

- **Synthetic**: written for parser coverage, not copied from real user code, proprietary code, or
  external projects.
- **Minimized**: contains only the Typhon syntax needed to exercise the parser behavior under test.
- **Redacted**: contains no secrets, credentials, tokens, private keys, internal hostnames,
  machine-specific paths, personal data, or proprietary identifiers.
- **Deterministic**: does not depend on local paths, timestamps, environment variables, random data,
  locale behavior, or filesystem ordering.
- **Parser-scoped**: asserts syntax shape, spans, parser diagnostics, or parser recovery without
  depending on analyzer, MIR, optimizer, runtime, CLI, or E2E expectations.
- **Traceable when practical**: includes a nearby test comment or case grouping that points to the
  grammar production or documents a grammar gap.

Use neutral identifiers such as `value`, `item`, `result`, `container`, `node`, or syntax-family
names when a fixture needs names. Avoid names that look like real services, customers, accounts,
hosts, or local directories.

## Static Source Input Rule

Typhon source inputs should usually be static `*.ty` fixture files read by parser fixture providers
or test cases. Inline Typhon snippets in Rust test files are reserved for trivial token-level or
expression-level cases where a separate fixture file would obscure the intent.

When a parser test grows beyond a single expression, a small operator example, or a token-level
case, promote the input into `tests/fixtures/data/<family>/<behavior>.ty` and pass the behavior name
through the parser fixture provider.

Existing parser tests may be removed and rewritten when a clean replacement better matches this
strategy than incremental reshaping. Do not preserve awkward test shapes solely for continuity.

## Canonical Serialized Parser Fixtures

The current parser fixtures are Typhon source inputs, Rust assertions, and reviewed text snapshots
of AST outlines and diagnostics. These snapshots are not a versioned machine-readable AST,
diagnostic, or recovery payload contract.

Schema versioning is therefore not yet applicable. It becomes required when the parser crate
introduces any canonical serialized parser fixture, such as:

- JSON, TOML, YAML, or similar serialized AST fixtures.
- Machine-readable parser diagnostic payload snapshots.
- Canonical parser recovery traces or parser event streams.
- Serialized expected parse trees consumed by tests.

When such fixtures are introduced, each serialized fixture family must document:

- Schema name and integer version.
- Owning parser layer and fixture directory.
- Required fields and optional fields.
- Redaction requirements for paths, source excerpts, and nondeterministic values.
- Migration notes whenever the schema changes.
- The smallest validation command that checks the serialized fixtures.

Schema changes must be reviewed separately from unrelated parser behavior changes.

## Parser Snapshot Review Fields

The [snapshot harness](../snapshots.rs) checks AST outlines and diagnostics against
[tracked baselines](../snapshots/). Prefer direct assertions when parser output is small and stable
enough to read in Rust tests; do not add snapshots solely to satisfy governance.

Snapshot update notes must include these fields:

- Parser layer: the syntax family, diagnostic family, or recovery behavior covered.
- Fixture input: the static `*.ty` fixture path or justified inline token/expression input.
- Change class: semantic parser behavior, formatting-only renderer change, redaction-only update,
  schema change, or test harness update.
- Expected impact: which node shape, span, diagnostic, or recovery expectation intentionally
  changed.
- Redaction review: confirmation that paths, secrets, machine names, timestamps, and proprietary
  identifiers are absent or redacted.
- Churn boundary: confirmation that unrelated parser snapshot churn is staged separately.
- Validation: targeted command used to regenerate or check the snapshot.

Reject parser snapshot updates that mix unrelated syntax families, combine semantic and
redaction-only changes without explanation, or include machine-specific output.

## Generated-Failure Promotion Rule

Proptest and fuzz failures must be shrunk to minimal parser counterexamples before parser generators
or fuzz strategies are changed. The minimized counterexample must then be promoted into one of these
durable parser regressions:

- A named `rstest` case that uses a static `*.ty` parser fixture.
- A named `rstest` case with an inline Typhon snippet only when the input is genuinely trivial,
  token-level, or expression-level.
- A static `*.ty` fixture under the relevant parser fixture family, referenced by a descriptive
  named case.

Generator or fuzz strategy changes must not hide a discovered parser failure before the named
regression exists and fails for the original bug. If a minimized counterexample exposes multiple
parser issues, split it into focused regressions before loosening or narrowing the generator.
