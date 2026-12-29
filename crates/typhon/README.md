# Typhon CLI

The `typhon` binary checks Typhon source files, emits LLVM IR for supported functions, and starts an
interactive shell. **It does not yet build native executables or run Typhon programs.**

## Try the CLI

After [setting up the workspace](../../CONTRIBUTING.md#development-setup), run these commands from
the repository root:

```shell
just run::help
just run::cli build --help
just run::cli version
```

`just run::cli` forwards its arguments to `typhon`. Without Just, use
`cargo run --package typhon -- <arguments>`. Use `typhon help <command>` for the exact options
accepted by the [argument parser](src/cli.rs).

## What works today

- **`typhon check [INPUT]`** parses source and runs semantic analysis without generating code. For a
  directory, `--all` searches recursively for `.ty` files. Otherwise the
  [checker](src/commands/check.rs) looks for `__main__.ty` or `__init__.ty`.
- **`typhon build [INPUT]`** parses a file, lowers top-level function declarations to MIR,
  optionally optimizes them, and writes LLVM IR. The [build handler](src/commands/build.rs) does not
  run the same semantic checks as `check`. Run `check` separately. `-O` defaults to `0`; `--release`
  alone does not change it.
- **`typhon`** starts the [REPL](../typhon-repl/README.md). The shell supports history and exits on
  `exit` or `quit`, but it does not evaluate expressions.
- **`typhon version`** prints version information. Add `--detailed` for the extended report.

To inspect the IR for a source file named `example.ty`:

```shell
typhon check example.ty
typhon build --emit-llvm -o example.ll example.ty
```

Without `-o`, `--emit-llvm` selects a `.ll` extension. Omitting both flags removes the input
extension but still writes IR. The output filename does not indicate that linking succeeded.

## Incomplete commands

`typhon run FILE` and `typhon FILE` both reach the [run handler](src/commands/run.rs), which reports
that execution is not implemented. `doc`, `fmt`, `init`, `lint`, `new`, `test`, and `watch` also
report unimplemented operations. These commands can return success without doing the requested work.
The [Rust development recipes](../../CONTRIBUTING.md#optional-just-workflows) are separate from
these Typhon language commands.

See the [proposed CLI specification](../../docs/cli/SPEC.md) for future commands and options, and
the [roadmap](../../ROADMAP.md#command-line-interface) for implementation status.
