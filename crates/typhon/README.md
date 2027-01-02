# Typhon CLI

The `typhon` binary checks source files, builds native executables, emits LLVM IR, and starts an
interactive shell.

For one explicit file, the [direct compiler `tyc`](../typhon-compiler/README.md#direct-compiler)
uses the same compiler library and diagnostic renderer. Unlike `typhon build`, `tyc` defaults to the
working directory rather than a source-relative profile directory.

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

## Current state

- **`typhon check [INPUT]`** parses source and runs semantic analysis without generating code. For a
  directory, `--all` searches recursively for `.ty` files. Otherwise the
  [checker](src/commands/check.rs) looks for `__main__.ty` or `__init__.ty`.
- **`typhon build FILE`** links a native executable from a standalone `.ty` file. The
  [entry point](../../docs/language/SPECIFICATION.md#87-standalone-executable-entry) must currently
  be `def main() -> int` or `def main() -> None`. **`typhon build --emit-llvm [INPUT]`** emits
  verified module IR without requiring an entry point.
- **`typhon`** starts the [REPL](../typhon-repl/README.md). The shell supports history and exits on
  `exit` or `quit`, but it does not evaluate expressions.
- **`typhon version`** prints version information. Add `--detailed` for the extended report.

## Compiler diagnostics

`check` and `build` write compiler errors to stderr and exit with status 1. Each diagnostic starts
with the file and, when available, a one-based line and column. The summary counts only files with
errors. For example, a block that switches from a tab to eight spaces produces:

```text
example.ty:3:1  error T1001
Tabs and spaces disagree on the block depth

  2   →       pass  1 tab
  3   ········pass  8 spaces

  fix  Use consistent indentation throughout the block.

1 error in 1 file
```

Columns count Unicode characters. Excerpts align markers by display width, with tab stops every
eight columns. Indentation errors use `→` for a tab and `·` for a space.

`--color auto` (the default) uses color when stderr is a terminal, unless `NO_COLOR` is nonempty or
`TERM=dumb`. `--color always` and `--color never` override automatic detection. For example,
`typhon check --color never example.ty` prints plain text even in a terminal.

The CLI uses `T1001` for ambiguous indentation, `T1002` for unmatched dedents, `T2001` for return
type mismatches and `T2002` for undefined names. Other errors identify the stage: parsing (`T1000`),
analysis (`T2000`), lowering (`T3000`), optimization (`T4000`) or code generation (`T5000`).

## Build inputs and output

Save this program in `example.ty`:

```python
def main() -> int:
    x: int = 40
    if x < 42:
        x = x + 2
    else:
        x = 1
    return x
```

```shell
typhon build example.ty
./target/debug/example
echo $?  # 42
```

The build exits 0. The executable prints nothing and exits 42. Building needs the host linker and
startup libraries through `clang` on macOS or `gcc` on Linux. Running the executable needs neither
the development tools nor a Typhon or Python runtime.

For `def main() -> None`, `return None`, a bare `return`, and reaching the end of the function all
give exit status 0. Explicit `int | None` annotations are not yet supported for native builds.

Native builds take one explicit `.ty` file, not a package, `__main__.ty`, `__init__.ty` or `-m`.
They support integer and boolean locals, integer comparisons, nested `if`/`elif`/`else`, early
returns and short-circuit `and` and `or` conditions. Zero is false; every other integer is true.

The compiler checks both arms for source errors. It requires every addition, subtraction and
negation on the executed path to fit in a signed 64-bit integer. Loops, calls and other arithmetic
remain unsupported. A failed build does not write IR in place of a program.

| Command                                      | Output                        |
| -------------------------------------------- | ----------------------------- |
| `typhon build src/example.ty`                | `src/target/debug/example`    |
| `typhon build --release src/example.ty`      | `src/target/release/example`  |
| `typhon build --emit-llvm src/example.ty`    | `src/target/debug/example.ll` |
| `typhon build --out-dir dist src/example.ty` | `dist/example`                |
| `typhon build -o app src/example.ty`         | `app`                         |

The default `target/` directory is relative to the source file. `--out-dir` replaces the profile
directory; `-o` (`--output`) sets the exact path instead. Both work with either output format.
Relative overrides start at the working directory. The two options conflict. The CLI creates missing
parent directories and replaces an earlier artifact only after a successful build.

`--release` selects the output profile. `-O` selects optimization level 0–3 (default 0). Native
builds pass this level to LLVM's target machine without running experimental MIR passes. For
`--emit-llvm`, nonzero levels opt into those passes. Module IR uses the same native values for
[eligible functions](../typhon-codegen-llvm/README.md#value-representations) but can also contain
functions that need runtime support. It does not add a process entry wrapper.

In IR mode, omitting the input selects the current directory. A directory selects `__main__.ty`,
then `__init__.ty`. `-m app.tools` takes precedence over a positional file and looks for
`app/tools.ty`, then `app/tools/__init__.ty`, relative to the working directory. These are module
lookups, not executable discovery.

## Incomplete commands

`typhon run FILE` and `typhon FILE` both reach the [run handler](src/commands/run.rs), which reports
that execution is not implemented. `doc`, `fmt`, `init`, `lint`, `new`, `test`, and `watch` also
report unimplemented operations. These commands are hidden from the main help listing. Invoking one
writes a diagnostic to stderr and exits with a nonzero status. The
[Rust development recipes](../../CONTRIBUTING.md#optional-just-workflows) are separate from these
Typhon language commands.

See the [proposed CLI specification](../../docs/cli/SPEC.md) for future commands and options, and
the [roadmap](../../ROADMAP.md#command-line-interface) for implementation status.
