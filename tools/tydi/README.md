# tydi

Tydi lints and formats Typhon's Rust sources without compiling the code. The library parses Rust
2024 with `ra_ap_syntax`. Run it alongside rustfmt, Clippy and cargo-deny. It does not invoke or
replace them.

## Run

From the workspace root:

```shell
just lint::tydi --package tydi
just lint::tydi -m short crates/typhon-parser/src/lib.rs
just lint::tydi --message-format json --rule source.missing_module_docs
just lint::tydi Cargo.toml
just format::rust --check -p tydi
just format::rust -p tydi
just format::tydi --check crates/typhon-parser/src
just build::release --locked --package tydi
target/release/tydi explain thought_groups.blank_before_return
target/release/tydi config show
target/release/tydi config validate
```

With no paths or packages, scan all workspace members including tydi. Repeat `--package` or supply
Rust files and directories, not both. Explicit Rust paths need no Cargo process. Pass one or more
`Cargo.toml` paths instead of Rust inputs to lint just those manifests. The root manifest selects
workspace declarations; a member manifest selects that member's declarations. `--package` checks the
selected packages and the workspace dependencies they inherit. A shared violation appears once in
the root manifest, not once per consumer.

Discovery uses locked, offline Cargo metadata without dependencies. Tydi never runs a build script
or expands a procedural macro. The parser is not a type checker. Assertion grouping recognizes
ordinary assertion macros in `#[test]`, `#[tokio::test]` and `#[rstest::rstest]` functions.
Consecutive `let` statements form one group regardless of line count. Intervening comments interrupt
groups.

`lint` checks documentation, file length, ordering, names, implementations, imports, module
boundaries, Cargo declarations, fixtures and tests. It writes compiler-style diagnostics to stderr.

`just format::rust` runs `just format::rustfmt` followed by `just format::tydi`. All three write by
default; add `--check` to check without writing. Use `-p` to narrow both steps. Tydi adjusts blank
lines between declarations, statements and module groups. `tydi fmt --check` prints rustfmt-style
diffs. Both tydi commands report invalid Rust. A `--rule` selector must belong to that command;
`explain` identifies the owner.

`modules.implementation_in_facade` keeps implementation items out of `src/lib.rs` even when it
declares no child modules. The same rule applies to submodule facades. Define declarative macros in
leaves; `#[macro_export]` still exposes them at the crate root. Required procedural macro entry
points and `unused_deps!` calls are allowed.

Rustfmt owns standard-library, external and crate-local import grouping, including on save.
`tydi lint` owns `spacing.invalid_import_gap` and `imports.split_attributed_imports`. Review
visibility, guards and comments before combining imports. Tydi never moves imports or inserts
attributes.

`imports.anonymous_dependency_import` recommends the
[shared macro](../../crates/typhon-macros/README.md) for private, bare `use dependency as _;`
markers, including groups under `#[rustfmt::skip]`. It reports once per `use` item. Keep qualified
traits such as `use std::io::Write as _;` explicit. Rustfmt wraps long macro calls; use separate
invocations for different guards:

```rust
#[cfg(test)]
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![criterion, insta, proptest, rstest];
```

- `--color auto` selects color per terminal stream and respects `NO_COLOR` and `TERM=dumb`. Use
  `--color always` or `--color never` to override detection.
- `-m short` prints one location per finding. `-m json` emits an uncolored versioned report on
  stdout with workspace-relative paths, half-open UTF-8 byte offsets, one-based lines and columns,
  rule IDs, limitations and exit status. Only `fmt --check` accepts `--diff` to include a manual
  spacing preview in short or JSON mode. Diffs can include manual suggestions. Only `edits` lists
  validated original byte ranges and replacements. `applied` lists files actually replaced.
- Exit codes are 0 for no blocking findings, 1 for remaining violations and 2 for invocation, policy
  or input failures. `--deny-warnings` makes advisories blocking without changing severity.

## Configure

Configure tydi in the workspace root's [tydi.toml](../../tydi.toml). The
[documented defaults](tydi.default.toml) list every configurable rule and setting. Tydi does not
load that reference file. Omitted values retain their built-in defaults.

Prefix the diagnostic ID with its command: `file_lines.long_file` becomes
`[lint.file_lines.long_file]`. Keep the ID unprefixed for `--rule` and `explain`. Use dotted keys
for one property and a table for several related properties:

```toml
[fmt.thought_groups]
  blank_before_continue.enabled = false

[lint.file_lines.long_file]
  severity         = "error"
  settings.minimum = 600

[lint.method_ordering.misordered_constructors.settings]
  alphabetical   = true
  case_sensitive = true
```

Categories only group rules. Set `enabled = false` to disable one rule. Rule-specific parameters go
under `settings`. Tydi rejects unknown keys, misplaced rules and controls for the wrong command.

- `fmt` accepts `fix`, not `severity`. Formatting violations always block a check. Set `fix = false`
  to report a gap but veto writes there even if another rule agrees. Disabling a rule instead
  removes its constraint; another rule can still require the same separator.
- `lint` accepts `severity` (`"warning"` or `"error"`), not `fix`. Lints never write files. The
  default file thresholds are 501 lines for review and 1,000 for an error. Only the highest
  applicable threshold fires.
- `source.invalid_syntax` is mandatory for both commands and has no configuration table. Syntax
  errors block success and prevent structural analysis of that file.

The setup rules compare one or two leading call bindings in selected tests, including `rstest`
tests. Both default to three tests; the minimum is two. `tests.repeated_setup` compares exact
bindings. `tests.unparameterized_setup` allows binding names and same-kind literals to vary. To
compare across files, select the test root and its modules together so tydi can match imports.

`fixtures.redundant_construction` needs only one use. It suggests a visible `rstest` fixture when it
simply wraps the same `Type::new` call with fixed or directly forwarded arguments. It also checks
setup in other fixtures. Ambiguous providers and computed inputs are skipped. Tydi does not rewrite
tests.

Comparison rules accept `settings.alphabetical` and `settings.case_sensitive`. Two dependency rules
start disabled: `dependencies.binary_dependency_in_library` and
`dependencies.tool_boundary_violation`. Both require a nonempty `settings.packages` list of package
names, not local aliases. Providing it enables the rule unless `enabled = false` is explicit. The
[workspace policy](../../tydi.toml) explicitly enables both, reserving `anyhow` for binary-only
packages and designating `tydi` as a tool.

Tools and compiler crates must not depend on one another. Both may depend on `typhon-macros`, listed
in `lint.dependencies.tool_boundary_violation.settings.shared_leaves`. A shared leaf cannot be a
tool or declare any dependencies, including dev, build and target-specific ones. Cargo-deny owns
compiler-stage dependency restrictions. Members inherit Rust 2024 and keep Cargo test autodiscovery
enabled. Put shared integration-test infrastructure under `tests/fixtures/`, not in
`tests/fixtures.rs`. Gate unit-test entry modules with `#[cfg(test)]`.

The [feature conventions](../../docs/conventions/toml.md) apply to direct requests, not features
enabled transitively. These checks never edit manifests:

- `dependencies.enabled_default_features` requires `default-features = false` in the workspace when
  the dependency declares `default`, even `default = []`. If member metadata is insufficient, tydi
  requests the locked, offline dependency graph at most once. It uses the package's declared
  features, not the active feature set. Missing or ambiguous evidence produces a nonblocking note
  and a JSON `limitations` entry.
- `dependencies.workspace_features` flags nonempty `features` lists in workspace dependencies.
  Request only what a member needs alongside `workspace = true`.
- `dependencies.forbidden_feature` rejects direct requests for `default` and any `package/feature`
  pairs in `settings.forbidden` (empty by default; Typhon forbids `tokio/full`). It follows aliases,
  including `alias/feature` and `alias?/feature` forwarding, across normal, development, build and
  target-specific declarations. The member's own `default` feature is allowed.

`tydi config validate` checks the configuration and member references. `tydi config show` prints the
effective policy. `tydi explain <category.rule>` shows a rule's command, example, defaults and
effective configuration. CI enforces workspace lint and formatting checks. Blocking findings and
operational errors fail the job; lint warnings remain advisory. Local `just verify` runs both tydi
formatting through `format::check` and tydi linting.

## Fixture contracts

The [test conventions](../../docs/conventions/rust-testing.md#fixture-injection-and-names) define
provider identity and naming. These five read-only lints default to errors:

- `fixtures.noncanonical_provider_name` checks the snake case name after unwrapping transparent
  layers and stripping `Fixture`.
- `fixtures.duplicate_provider` reports later providers for the same type and points to the first.
  Select the whole package or workspace for comparisons across files.
- `fixtures.missing_struct_suffix` checks dedicated test structs returned by providers in the same
  module, not every struct used by tests.
- `fixtures.unnamed_return_type` rejects anonymous shapes and recognized collections, including
  those behind simple local type aliases.
- `tests.standalone_helper` rejects ordinary free functions in test and fixture files, test-only
  modules and test bodies. It excludes methods, closures, tests and providers.

Tydi compares syntax, not compiler type IDs. It follows explicit imports and simple local aliases.
Local and crate-relative names and types with non-lifetime generic arguments are compared only
within their module. Conditional imports, glob imports, generic aliases, cross-module re-exports and
macro-generated declarations may require manual review. Select both parent and child files to check
out-of-line test modules with custom names. An unresolved type is not proof of a duplicate. Review
whether methods are cohesive with their owner.

## Case descriptions

On `rstest` functions, `tests.missing_case_description` rejects `#[case(...)]` but not parameter
markers such as `#[case]`. `tests.generic_case_description` rejects the lowercase labels `case`,
`example`, `fixture`, `invalid`, `ok`, `one`, `success`, `test` and `valid`, optionally followed by
an underscore and/or digits. Describe the behavior instead: `#[case::empty_input("")]` rather than
`#[case::test_1("")]`. Review other descriptions for meaning manually.

## Evidence and limitations

The checker follows explicit local paths and aliases. It does not resolve arbitrary Rust names,
evaluate every `cfg` expression or infer return types. It can miss conditional exports, renamed
framework crates, custom entry paths and indirect fixture calls. Clippy limits absolute paths.
Review type imports, aliases and module-qualified free functions manually. Literal `include!` inputs
are exempt from the header rule only when their including source is selected. `include_str!` is not
an exemption. Typhon’s [workspace policy](../../tydi.toml) makes all `tests.*` and `fixtures.*`
findings blocking, including ambiguous calls. An uncertain call requires clarification, not an
assumption that a fixture was called. File cohesion remains advisory. Tydi checks test-double
terminology separately in provider names, test function names, bindings and documentation comments.

## Safety and testing

Only existing line breaks are adjusted. Inline gaps, inconsistent line endings within a gap,
conflicting proposals and recognized source observers such as `line!()` require manual review. Tydi
preserves indentation, comments, attributes, skipped regions, macro contents and unaffected bytes.
It reparses the result, compares syntax and tokens, and checks that no further edits are needed.
Like rustfmt, it can shift source locations. It cannot detect every indirect tracked caller,
span-sensitive expansion or external reader of the file. `lint` is always read-only.

Parse or read errors prevent batch writes. On Unix, tydi verifies identity and contents before
atomic replacement in the same directory, preserving permission bits. It refuses linked or read-only
files. Avoid concurrent editing: there is no filesystem lock. A replacement failure stops the batch
with exit 2; earlier replacements are not rolled back. Other platforms are check-only.

For a new rule, add a CLI fixture that fails for the intended reason. Register a stable ID and
expectation in [the catalog](src/rules.rs) and document its defaults in `tydi.default.toml`.
Implement the check in its shared syntax pass and test both the finding and a similar input that
must stay clean. Run `just test::package --locked tydi` and check the package with its own binary.
Keep findings in other packages separate from tool tests.

Use `cargo bench --locked -p tydi --bench analysis` for the parser and in-process analysis
benchmarks. For end-to-end timing, build the release binary first and measure it directly, outside
Cargo and Just.
