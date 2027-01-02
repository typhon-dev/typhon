# typhon-compiler

This package provides the `tyc` compiler and the `typhon_compiler` library. Both `tyc` and the
[project CLI](../typhon/README.md) call the library directly. Neither runs the other.

## Direct compiler

`tyc` compiles one explicit `.ty` file without searching for a package or module. Build it with
`just build::debug -p typhon-compiler` or try `just run::compiler --help` from the workspace root.
With `target/debug` on your `PATH`, save this as `example.ty`:

```python
def main() -> int:
    return 42
```

```shell
tyc example.ty  # Compiler exits 0
./example       # Program runs separately
echo $?         # 42
```

| Command                             | Result                                       |
| ----------------------------------- | -------------------------------------------- |
| `tyc src/example.ty`                | Link `./example` in the working directory.   |
| `tyc src/example.ty -o app`         | Write the executable to `app`.               |
| `tyc src/example.ty --out-dir dist` | Write the executable to `dist/example`.      |
| `tyc src/example.ty --check`        | Parse and analyze without generating a file. |
| `tyc src/example.ty --emit-llvm`    | Write verified module IR to `./example.ll`.  |

`-o` (`--output`) sets the exact path for either output format. `--out-dir` sets only the directory.
They cannot be combined. `--check` conflicts with both and with `--emit-llvm`. Only native output
requires a
[standalone entry point](../../docs/language/SPECIFICATION.md#87-standalone-executable-entry) and
the host linker. Both output modes use optimization level zero.

The compiler exits 0 on success, 1 for compilation, linking or I/O failures, and 2 for invalid
command usage. It writes [compiler diagnostics](../typhon/README.md#compiler-diagnostics) to stderr
with the same `--color auto|always|never` choices as `typhon`.

## Compilation requests

Call [`Request::compile`](src/pipeline.rs) with one of these targets:

| Target                            | Result after successful parsing and semantic analysis       |
| --------------------------------- | ----------------------------------------------------------- |
| `Target::Check`                   | `Artifact::Checked`, without lowering or generating code    |
| `Target::Mir`                     | Owned, unoptimized MIR lowered with the analysis context    |
| `Target::LlvmIr { opt_level: 0 }` | Verified LLVM IR without running custom optimization passes |
| `Target::Native { opt_level: 0 }` | Host object with a platform entry point, ready to link      |

Each request owns its stage contexts for the duration of the call. Successful results include
analysis warnings. Errors identify the failing stage and include byte spans relative to the input
when available. A failure returns no artifact. The [renderer](src/diagnostics.rs) writes errors,
source excerpts, hints and summaries to a supplied writer. Callers choose color and output streams
or consume structured diagnostics without rendering them.

`Target::LlvmIr` emits the whole module without requiring a `main` or adding a platform wrapper. The
backend applies the [same native proof](../typhon-codegen-llvm/README.md#value-representations) to
each function as it does for standalone builds. Other functions retain runtime layouts. The compiler
records these choices before MIR optimization and the backend rechecks native functions afterward,
so changing optimization levels does not change function signatures.

For `Target::Native`, the [analyzer](../typhon-analyzer/src/analysis/entry.rs) selects a local
`main` after checking the entire module. Native requests currently require a concrete `int` or
`None` return annotation. The compiler lowers that declaration by identity. The
[native backend](../typhon-codegen-llvm/README.md#standalone-executables) supports
[integer locals and arithmetic](tests/fixtures/data/integer_locals.ty), boolean locals,
[conditional reassignment](tests/fixtures/data/conditional_locals.ty) and early returns. It does not
support loops or calls to other functions. `Artifact::Native` holds an in-memory object.
`Request::compile` accepts source text and never publishes files or runs a program. Both binaries
select a destination and call [`output::publish`](src/output.rs) separately. It protects the input,
creates parent directories and replaces an earlier artifact only after the new file is ready.

## Integration tests

Run `just test::package --locked typhon-compiler`. The [pipeline tests](tests/pipeline.rs) submit
[Typhon programs](tests/fixtures/data/) through the public request API. They check MIR, verified IR
and diagnostics, including current limits on classes and nested functions. The
[builder tests](../typhon-mir-builder/tests/) separately exercise those lowering routines with
constructed ASTs. The [logical operator tests](tests/logical.rs) check skipped operands, retained
values and branch targets, including verified IR at optimization levels zero through three.

The [native request tests](tests/native.rs) distinguish entry validation from ordinary module
analysis. The [`tyc` tests](tests/tyc.rs) and [`typhon` tests](../typhon/tests/cli.rs) link and
execute the result in fresh directories.

## Current state

A successful check does not imply the module can be lowered.
[Module lowering](../typhon-mir-builder/src/modules.rs) currently accepts only function declarations
at the top level. Other statements, including calls, are errors rather than silently omitted code.
Passing analysis results to the builder does not eliminate its
[type fallbacks](../typhon-mir-builder/README.md#usage-modes).

Even when lowering succeeds, code generation can fail. For example, `x or y` with `x: bool` and
`y: int` can pass type checking as `bool | int`, but the
[LLVM backend](../typhon-codegen-llvm/README.md#object-representation) cannot combine the boolean
and object pointer in one `Phi` instruction.

The compiler checks for
[undefined operands and duplicate results](../typhon-mir/README.md#value-identity) before returning
MIR or running experimental passes. The backend checks its inputs independently, including the
unoptimized path. Only explicit IR requests at nonzero optimization levels run experimental MIR
passes. LLVM verification checks IR structure, not correctness of those transformations or
compatibility with the [runtime ABI](../typhon-runtime/README.md#native-runtime-compatibility). No
target here links or executes a program.
