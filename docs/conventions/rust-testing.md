# Rust Tests and Fixtures

Use this guide when authoring or reviewing Rust tests, test attributes, fixture providers, and test
setup. [Compiler testing architecture](../architecture/compiler-testing.md) separately owns stage
isolation, snapshots, diagnostics, and end-to-end fixture contracts.

## Enforcement

All `tests.*` and `fixtures.*` findings block the [workspace lint check](../../tydi.toml). Run
`just lint::tydi` for the whole workspace so the checker can compare setup across modules. Preserve
assertions, inputs, and coverage when reorganizing tests.

## Test Placement and Attributes

- Use inline `#[cfg(test)]` modules, sibling `tests.rs` files for extracted unit tests, or
  integration tests under the package-root `tests/` directory. Do not name extracted files
  `*_tests.rs`.
- Qualify `#[rstest::rstest]` and `#[rstest::fixture]`. Recognize supported local aliases and nested
  `cfg_attr` forms during review; unrelated derive-helper attributes are unaffected.
- Describe the behavior or boundary of each parameterized case, e.g. `#[case::empty_input(...)]`.
  Tydi rejects missing and [generic descriptions](../../tools/tydi/README.md#case-descriptions).
  Parameter-level `#[case]` remains valid. Review the meaning of descriptions manually.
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

An `#[rstest::fixture]` function provides a test input. Static input files are not providers.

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
documentation. Put fixture functions, supporting types, and their methods in leaf files alongside
it. Use explicit child paths relative to the entry file where needed, for example
`#[path = "parsers.rs"] mod parsers;`. Tests may continue to import members through `fixtures::...`.

The parser, lexer, analyzer, and MIR optimizer keep shared fixture infrastructure under
`tests/fixtures/`, outside Cargo's integration-test roots. Keep Cargo test autodiscovery enabled
rather than maintaining explicit `[[test]]` inventories to exclude shared infrastructure.

Keep static parser inputs in their existing `tests/fixtures/data/` families. See the
[parser fixture governance](../../crates/typhon-parser/tests/fixtures/README.md) for source-input
hygiene, minimization, and snapshot traceability. Do not change those contracts to satisfy an
organizational preference.

## Fixture Injection and Names

Use one provider per underlying type in each package's unit-test scope and one in its
integration-test scope. All integration targets in a package share that scope. Parameterize variants
with `#[with]` and typed scenarios. Use `#[from]` for a descriptive local binding rather than
another provider. Inject providers even when composing fixtures; do not call them directly.

- Derive the provider's snake case name from its return type. Ignore references and recursively
  unwrap `Box`, `Arc`, `Rc`, `Cell`, `RefCell`, `Mutex` and `RwLock`. For example, both `AstNode`
  and `Arc<AstNode>` use `ast_node` and cannot have separate providers in one scope.
- End dedicated fixture struct names in `Fixture`. Drop that suffix when naming providers:
  `TokensFixture` becomes `tokens`. Wrap tuples and collections in named structs; a type alias
  neither creates a distinct type nor replaces a wrapper.
- Do not add `Fixture` to production types, scenario enums or builders merely because tests use
  them. A builder that constructs a fixture is not itself the injected fixture.
- Neither provider names nor injected bindings may contain `fixture`, ignoring case. Data-only case
  and value parameters are exempt.

## Test Operations

Do not define standalone helper functions in test or fixture code, including named functions inside
other functions. Inject setup, express input variations as data, and keep repeated operations on the
fixture, builder or other type they operate on. Trait implementations and local closures are
appropriate for protocol behavior and local operations. Do not create a utility type just to house
unrelated functions. Keep methods adjacent to the type in a single inherent implementation.

See [tydi's fixture checks](../../tools/tydi/README.md#fixture-contracts) for resolution limits.

## Shared Setup and Cases

- **Ambiguous calls:** make the target unambiguous when conditional or reassigned bindings obscure a
  possible fixture call. The ambiguity blocks the check; it is not proof of a direct call.
- **Parameterization:** use described cases for assertion loops with named iteration bindings and
  groups of three or more parameterless sibling tests differing only in literal values. Discard-only
  repetition loops are exempt.
- **Reusable setup:** inject shared setup for repeated leading call bindings across related tests.
  Parameterize fixtures when inputs vary. Literal-only bindings and actions on injected values are
  not setup. See [tydi configuration](../../tools/tydi/README.md#configure) for thresholds.
- **Existing fixtures:** inject an accessible fixture wrapping the same constructor instead of
  repeating that construction, including in other fixtures. Use `#[with(...)]` for different inputs
  and `#[from(...)]` to rename a binding.

Keep cases independently understandable. Use case parameters for data and fixtures for setup.

## Test-Double Terminology

Name test inputs and providers for the values they represent. Avoid terms such as `mock`, `fake`,
`dummy`, or `test_double` in project-owned test identifiers and documentation comments. Preserve
external API names. This check does not scan arbitrary string contents or ordinary comments.

## Verification

Run `just test::package --locked <name>` for targeted tests and `just verify` for the complete
workspace gate. Review case descriptions, fixture semantics, and coverage manually; passing lint
checks alone does not establish those properties.
