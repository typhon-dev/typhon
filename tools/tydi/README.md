# tydi

Tydi checks Typhon's Rust source conventions without compiling the code. The library parses Rust
2024 with `ra_ap_syntax`; the CLI reports syntax errors, missing `//!` headers, file length,
declaration spacing and statement grouping. Run it alongside rustfmt and Clippy, not instead of
them.

## Run

From the workspace root:

```shell
just build::release --locked --package tydi
target/release/tydi lint --package tydi
target/release/tydi lint -m short crates/typhon-parser/src/lib.rs
target/release/tydi lint --message-format json --rule source.module_docs
target/release/tydi fmt --check crates/typhon-parser/src
target/release/tydi explain thought_groups.blank_before_return
target/release/tydi config show
target/release/tydi config validate
```

With no paths or packages, scan all workspace members including tydi. Repeat `--package` or supply
files and directories, not both. Explicit paths need no Cargo process. Package discovery uses
locked, offline Cargo metadata without dependencies. It never runs a build script or expands a
procedural macro. The parser is not a type checker. Assertion grouping recognizes ordinary assertion
macros in `#[test]` functions, not arbitrary test frameworks.

`lint` checks documentation and file length, not layout. It writes compiler-style diagnostics to
stderr. `fmt --check` checks declaration and statement spacing only, printing rustfmt-style diffs to
stdout. Both commands report invalid Rust. A `--rule` selector must belong to that command;
`explain` identifies the owner. There is no combined `check` command.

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

## Safety and testing

This version is read-only. A diff shows the expected layout, not a certified edit. Even whitespace
can change `line!()`, tracked caller locations or the bytes read by another program. `fix = true`,
`lint --fix` and writing `fmt` are unavailable. No command rewrites source.

For a new rule, add a CLI fixture that fails for the intended reason. Register a stable ID and
expectation in [the catalog](src/rules.rs), implement the check in its shared syntax pass, and test
both the finding and a similar input that must stay clean. Run `just test::package --locked tydi`
and check the package with its own binary. Keep findings in other packages separate from tool tests.
