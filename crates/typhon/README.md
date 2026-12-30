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
- **`typhon build [INPUT]`** uses the same [compiler library](../typhon-compiler/README.md) as
  `check`, then lowers top-level functions to MIR and writes verified LLVM IR. Other top-level
  statements are rejected. Nonzero `-O` levels opt into experimental MIR optimizations. The default
  is `0`; `--release` alone does not change it.
- **`typhon`** starts the [REPL](../typhon-repl/README.md). The shell supports history and exits on
  `exit` or `quit`, but it does not evaluate expressions.
- **`typhon version`** prints version information. Add `--detailed` for the extended report.

## Build inputs and output

`typhon build` selects one source file. With no input, it searches the current directory.

| Input                       | Search order                                                                         |
| --------------------------- | ------------------------------------------------------------------------------------ |
| `typhon build example.ty`   | Use the specified file directly.                                                     |
| `typhon build app/`         | Try `app/__main__.ty`, then `app/__init__.ty`.                                       |
| `typhon build -m app.tools` | Try `app/tools.ty`, then `app/tools/__init__.ty`, relative to the working directory. |

`-m` (or `--module`) takes precedence over a positional input. It does not use that input as a
search directory.

To inspect the IR, save this function in `example.ty`:

```python
def answer() -> int:
    return 42
```

`build` includes the frontend checks. Use `check` alone when no output is needed. A checked function
can still fail during lowering. For example, the
[statement lowerer](../typhon-mir-builder/src/statements/lowerer.rs) does not handle `pass`.

```shell
typhon check example.ty
typhon build --emit-llvm -o example.ll example.ty
```

Without `-o`, `--emit-llvm` selects a `.ll` extension. Omitting both flags removes the input
extension from the selected source path but still writes IR. Neither mode invokes a linker.

## Incomplete commands

`typhon run FILE` and `typhon FILE` both reach the [run handler](src/commands/run.rs), which reports
that execution is not implemented. `doc`, `fmt`, `init`, `lint`, `new`, `test`, and `watch` also
report unimplemented operations. These commands are hidden from the main help listing. Invoking one
writes a diagnostic to stderr and exits with a nonzero status. The
[Rust development recipes](../../CONTRIBUTING.md#optional-just-workflows) are separate from these
Typhon language commands.

See the [proposed CLI specification](../../docs/cli/SPEC.md) for future commands and options, and
the [roadmap](../../ROADMAP.md#command-line-interface) for implementation status.
