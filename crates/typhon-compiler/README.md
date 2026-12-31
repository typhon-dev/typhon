# typhon-compiler

The compiler library coordinates one Typhon module at a time. It takes source text and a path for
module naming and diagnostics; it does not discover projects, read files, or write artifacts. The
[CLI](../typhon/README.md) calls it directly for both `check` and `build`.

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
when available. The caller owns diagnostic presentation. A failure returns no artifact.

For `Target::Native`, the [analyzer](../typhon-analyzer/src/analysis/entry.rs) selects a local
`main` after checking the entire module. Native requests currently require a concrete `int` or
`None` return annotation. The compiler lowers that declaration by identity. No other function can be
called in the supported native subset. `Artifact::Native` holds an in-memory object; the caller
selects a destination and invokes `link` on it. `Request::compile` itself does not publish files or
run a program.

## Integration tests

Run `just test::package --locked typhon-compiler`. The [pipeline tests](tests/pipeline.rs) submit
[Typhon programs](tests/fixtures/data/) through the public request API. They check MIR, verified IR
and diagnostics, including current limits on classes and nested functions. The
[builder tests](../typhon-mir-builder/tests/) separately exercise those lowering routines with
constructed ASTs. The [logical operator tests](tests/logical.rs) check skipped operands, retained
values and branch targets, including verified IR at optimization levels zero through three.

The [native request tests](tests/native.rs) distinguish entry validation from ordinary module
analysis. The [CLI tests](../typhon/tests/cli.rs) link and execute the result.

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
