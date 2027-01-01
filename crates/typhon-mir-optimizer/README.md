# typhon-mir-optimizer

MIR optimization passes for the Typhon compiler.

This crate provides transformations over MIR, supporting analyses and validation helpers, and a
configurable pass manager. It operates on MIR supplied by callers rather than parsing source text.

## Current Behavior

The pass manager runs enabled constant folding and dead-code elimination until no further changes
are reported or the configured iteration limit is reached. Reference-count optimization uses
liveness results and a fresh escape-analysis state. At module scope, the pass manager repeats
function-local optimization if the inliner reports a nonzero call-site count.

The [constant folder](src/passes/constant_fold.rs) visits blocks before dead-code elimination,
including branches the program never takes. It uses checked integer negation, addition, subtraction,
multiplication, division, floor division and remainder. If the operation overflows `i64` or has a
zero divisor, the folder leaves it in MIR rather than wrapping the result or failing compilation.
This is a limit on folding, not a definition of the language's integer range.

Passes identify results by their explicit `ValueId`, not by position or local variable index.
Folding preserves the result ID. Dead-code elimination follows terminator edges and traces operands
transitively from terminators and side effects. It drops predecessor references and phi inputs from
unreachable blocks without renumbering surviving results. Calls and method calls are retained even
if their results are unused. A `Void` call has no result, while a `None` call produces a value.

The pass manager does not invoke [static single assignment (SSA) construction](src/passes/ssa.rs).
That separate pass tracks definitions and inserts phi nodes with fresh result IDs and empty incoming
lists. It does not rewrite loads or populate phi inputs. The
[SSA validator](src/validation/ssa_validator.rs) checks repeated local assignments, phi placement,
and predecessor agreement. It does not check whether definitions dominate their uses.

`EscapeAnalysis::analyze_module` replaces the previous module's results. Escape queries take the
function name and its local `ValueId`, so equal IDs in different functions do not share escape
facts. This does not change the module-wide value-to-name mapping used for call resolution.

Points-to propagation, parameter-escape summaries, and inlining body replacement also remain
unfinished. An inlining count does not establish that the callee body replaced a call site. Integer
power folding rejects negative exponents and narrows nonnegative exponents to 32 bits.

## Configuration and Usage

`OptimizerConfig` controls enabled passes, iteration limits, and inlining thresholds. It provides
presets for levels 0 through 3; level 2 is the default. `optimize_module` uses that default, while
`optimize_module_with_config` accepts an explicit configuration:

```rust
use typhon_mir::module::MirModule;
use typhon_mir_optimizer::config::OptimizerConfig;
use typhon_mir_optimizer::error::OptimizerResult;

fn optimize(module: &mut MirModule) -> OptimizerResult<()> {
    let config = OptimizerConfig::level3();

    typhon_mir_optimizer::optimization::optimize_module_with_config(module, &config)
}
```

The `optimization` module owns these entry points, including `optimize_function`, which accepts a
single function and configuration. `PassManager` also exposes statistics for its optimization work.
The [configuration](src/config.rs) and [pass manager](src/pass_manager.rs) define the available
options and execution behavior.

## Testing

Run `just test::package --locked typhon-mir-optimizer` from the workspace root. The
[compiler testing strategy](../../docs/architecture/compiler-testing.md) describes stage-local
inputs, correctness coverage, and the separation of benchmarks from deterministic tests.
