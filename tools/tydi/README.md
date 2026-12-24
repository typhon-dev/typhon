# tydi

Tydi checks Typhon's Rust source conventions without compiling the code. The library parses Rust
2024 with `ra_ap_syntax`. Run it alongside rustfmt, Clippy and cargo-deny. It does not invoke or
replace them.

## Run

From the workspace root:

```shell
just lint::tydi --package tydi
just lint::tydi -m short crates/typhon-parser/src/lib.rs
just lint::tydi --message-format json --rule source.module_docs
just format::tydi crates/typhon-parser/src
just build::release --locked --package tydi
target/release/tydi explain thought_groups.blank_before_return
target/release/tydi config show
target/release/tydi config validate
```

With no paths or packages, scan all workspace members including tydi. Repeat `--package` or supply
Rust files and directories, not both. Explicit Rust paths need no Cargo process. Use a member's
`Cargo.toml` alone for a manifest-only lint. Workspace, package and manifest discovery use locked,
offline Cargo metadata without dependencies. Tydi never runs a build script or expands a procedural
macro. The parser is not a type checker. Assertion grouping recognizes ordinary assertion macros in
`#[test]` functions, not arbitrary test frameworks.

`lint` checks documentation, file length, ordering, names, implementations, imports, module
boundaries, Cargo declarations, fixtures and tests. It writes compiler-style diagnostics to stderr.
`fmt --check` checks spaces between declarations, statements, module groups and guarded import
groups. It prints rustfmt-style diffs to stdout. It never moves items. Both commands report invalid
Rust. A `--rule` selector must belong to that command; `explain` identifies the owner. There is no
combined `check` command.

- `--color auto` selects color per terminal stream and respects `NO_COLOR` and `TERM=dumb`. Use
  `--color always` or `--color never` to override detection.
- `-m short` prints one location per finding. `-m json` emits an uncolored versioned report on
  stdout with workspace-relative paths, half-open UTF-8 byte offsets, one-based lines and columns,
  rule IDs, limitations and exit status. Only `fmt --check` accepts `--diff` to include a manual
  spacing preview in short or JSON mode.
- Exit codes are 0 for no blocking findings, 1 for remaining violations and 2 for invocation, policy
  or input failures. `--deny-warnings` makes advisories blocking without changing severity.

## Configure

The optional `tydi.toml` at the workspace root overrides built-in conventions. For example:

```toml
[thought_groups.rules]
  blank_before_continue.enabled = false

[file_lines.rules.cohesion]
  enabled  = true
  severity = "warning"

  [file_lines.rules.cohesion.settings]
    minimum = 600
```

Categories only group rules. `enabled` and `severity` control a rule, while its `settings` table
controls policy values. The default file thresholds are 501 lines for review and 1,000 for an error.
Only the highest applicable threshold fires. A disabled spacing rule imposes no constraint; another
rule can still require the same separator. Syntax errors always block and prevent structural
analysis of that file.

Comparison rules accept `settings.alphabetical` and `settings.case_sensitive`. Configured rules stay
inactive without their input data. The [workspace policy](../../tydi.toml) reserves `anyhow` for
binary-only packages and designates `tydi` as a tool. Other opt-in settings are:

| Rule                                | Setting and example                                           |
| ----------------------------------- | ------------------------------------------------------------- |
| `imports.qualified_macros`          | `paths = ["diagnostics::info"]`                               |
| `dependencies.direction`            | `forbidden = [["consumer", "provider"]]`                      |
| `features.optional_dependency_gate` | `packages = ["provider"]`                                     |
| `features.forwarding`               | `chains = [["app/export", "library/emit", "provider/write"]]` |

Use actual package names, not dependency aliases. Feature edges are checked against the local alias.
`config validate` checks member references. Use `explain` to see a rule's command, example and
resolved policy. CI reports violations without enforcing the workspace baseline. Operational errors
still fail the job. These checks are opt-in locally and not part of `just verify`.

## Evidence and limitations

The checker follows explicit local paths and aliases. It does not resolve arbitrary Rust names,
evaluate every `cfg` expression or infer return types. It can miss conditional exports, renamed
framework crates, custom entry paths and indirect fixture calls. Standard-library member imports are
recognized conservatively. Literal `include!` inputs are exempt from the header rule only when their
including source is selected. `include_str!` is not an exemption. Test setup and case suggestions
are warnings, not automatic refactors. The existing advisory script remains independent.

## Safety and testing

This version is read-only. A diff shows the expected layout, not a certified edit. Even whitespace
can change `line!()`, tracked caller locations or the bytes read by another program. `fix = true`,
`lint --fix` and writing `fmt` are unavailable. No command rewrites source.

For a new rule, add a CLI fixture that fails for the intended reason. Register a stable ID and
expectation in [the catalog](src/rules.rs), implement the check in its shared syntax pass, and test
both the finding and a similar input that must stay clean. Run `just test::package --locked tydi`
and check the package with its own binary. Keep findings in other packages separate from tool tests.

Use `cargo bench --locked -p tydi --bench analysis` for the parser and in-process analysis
benchmarks. For end-to-end timing, build the release binary first and measure it directly, outside
Cargo and Just.
