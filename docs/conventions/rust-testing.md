# Rust Tests and Fixtures

Use this guide when authoring or reviewing Rust tests, test attributes, fixture providers, and test
setup. [Compiler testing architecture](../architecture/compiler-testing.md) separately owns stage
isolation, snapshots, diagnostics, and end-to-end fixture contracts.

## Policy and Existing Debt

Unless marked advisory, these are blocking coding/review policies, not a claim that Typhon has an
installed source-aware checker or a passing workspace-wide policy gate. Existing violations need
scoped remediation. Keep test-suite restructuring focused and tested; do not weaken expectations to
make a report green.

## Test Placement and Attributes

- Use inline `#[cfg(test)]` modules, sibling `tests.rs` files for extracted unit tests, or
  integration tests under the package-root `tests/` directory. Do not name extracted files
  `*_tests.rs`.
- Qualify `#[rstest::rstest]` and `#[rstest::fixture]`. Recognize supported local aliases and nested
  `cfg_attr` forms during review; unrelated derive-helper attributes are unaffected.
- Give parameterized cases names, such as `#[case::empty_input(...)]`. Parameter-level `#[case]`
  remains valid. Naming syntax is required; the quality of a name still needs human review.
- Cover successful behavior, invalid inputs, boundaries, and diagnostic quality. Use property
  testing, snapshots, benchmarks, and mutation testing where they answer a concrete question.

## Unit-Test Organization

When tests push an implementation file toward the
[file-length limits](rust-structure.md#file-length), extract them rather than adding another nested
production module:

- Use a `tests.rs` leaf scoped to the owning module, such as `src/passes/tests.rs`, or a
  crate-scoped `src/tests.rs` leaf.
- For multiple cohesive test groups, use `src/tests.rs` as a routing-only facade with leaf files
  under `src/tests/`, such as `src/tests/ssa.rs`. These leaf names need not be `tests.rs`; they must
  not use the `_tests.rs` suffix.
- Gate unit-test entry modules with `#[cfg(test)]`. Keep shared test infrastructure out of normal
  production compilation, and follow the module-documentation and no-`mod.rs` rules.
- Keep test facades routing-only and their child files as leaves. The test-only layout allowance
  does not permit additional production facade layers or arbitrarily nested test hierarchies.
- Choose module scope to preserve access to the behavior under test. Rust sibling modules cannot
  access each other's private members; test through the owning API where practical and review any
  necessary internal visibility changes. Do not make implementation details public merely to move
  tests.

Extracted tests remain unit tests within the package's library or binary test target, not separate
Cargo integration-test roots. Preserve their assertions, cases, fixture injection, and stage
isolation. Fixture-provider definitions still follow the
[fixture-location rules](#fixture-location).

## Fixture Location

A fixture is an annotated provider, not every helper function or static input file.

Unit-test fixture definitions belong in package-root `src/fixtures.rs` or files under
`src/fixtures/`.

Integration-test fixture implementations belong under package-root `tests/fixtures/`. Shared fixture
infrastructure must not itself be an automatically discovered integration-test root. In particular,
do not create a top-level `tests/fixtures.rs`, even if it only routes modules: Cargo also compiles
that file as an independent test executable.

Under the no-`mod.rs` policy, a shared entry module can live at `tests/fixtures/support.rs`. Each
actual integration-test root can include it with:

```rust
#[path = "fixtures/support.rs"]
mod fixtures;
```

Keep that shared entry module routing-only: module declarations, imports/re-exports, attributes, and
documentation. Put fixture functions, supporting types, and helper implementations in leaf files
alongside it. Use explicit child paths relative to the entry file where needed, for example
`#[path = "parsers.rs"] mod parsers;`. Tests may continue to import members through `fixtures::...`.

The parser, lexer, analyzer, and MIR optimizer currently have top-level fixture files that Cargo
discovers as test targets. Relocating those files and adjusting consumer paths is separate source
remediation; making them routing-only does not fix discovery. Keep Cargo test autodiscovery enabled
rather than maintaining explicit `[[test]]` inventories to exclude shared infrastructure.

Keep static parser inputs in their existing `tests/fixtures/data/` families. See the
[parser fixture governance](../../crates/typhon-parser/tests/fixtures/README.md) for source-input
hygiene, minimization, and snapshot traceability. Do not change those contracts to satisfy an
organizational preference.

## Fixture Injection and Names

- Obtain values from annotated fixture providers through fixture injection, not authored direct
  calls that resolve to those functions. This also applies when composing fixtures or preparing
  parameterized inputs.
- Fixture-function names and injected parameter bindings must not contain `fixture`, ignoring case.
  Backing type names and data-only case/value parameters are exempt.
- Distinguish fixture providers from ordinary builders and helper functions before applying these
  rules. Do not infer a violation solely from a matching identifier spelling.

## Advisory Analysis

These findings are review suggestions, not blocking violations:

- **Ambiguous resolution:** report fixture-relevant calls whose targets cannot be resolved uniquely
  because of conditional or reassigned bindings. Do not turn uncertainty into a speculative error.
- **Parameterization:** suggest described cases for assertion-containing loops with named iteration
  bindings. Also flag at least three parameterless sibling tests whose bodies have the same
  structure but differ in literal values. Discard-only repetition loops are exempt.
- **Reusable setup:** suggest fixture injection for repeated leading call bindings across related
  tests. Prefer parameterized fixtures when inputs vary. Literal-only bindings and actions on
  injected values are not setup. See [tydi configuration](../../tools/tydi/README.md#configure) for
  thresholds.
- **Existing fixtures:** prefer an accessible fixture wrapping the same constructor over repeating
  that construction, including in other fixtures. Use `#[with(...)]` for different inputs and
  `#[from(...)]` to rename a binding.

Do not introduce meaningless fixture abstractions or parameterization merely to silence a
suggestion. Keep cases independently understandable and failures diagnostic.

## Test-Double Terminology

This check is **advisory**. Flag owned identifiers and documentation comments using terms such as
`mock`, `fake`, `dummy`, or similar test-double terminology. Preserve recognized external API names
and do not scan arbitrary string contents. It is not a blanket ban on ordinary comments, prose, or
discussion of testing techniques, and it does not require mechanical renaming to silence a report.

Confidentiality requirements, fixture redaction rules, explicit prohibited-identifier requirements,
and configured blocking disallowed-name lints remain mandatory. The separate complete-implementation
and TODO policies still apply; advisory terminology does not permit placeholder behavior.

## Verification

Run targeted tests from the workspace root with `cargo test --package <name>`, and use the commands
in [CONTRIBUTING.md](../../CONTRIBUTING.md#development-commands) for broader checks. Qualified
attributes, fixture resolution, naming, and structural opportunities are not all covered by rustfmt,
Clippy, or the existing shell reports. State which checks actually ran and what remains a manual
review obligation.
