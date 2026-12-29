# typhon-mir-optimizer

MIR optimization passes for the Typhon compiler.

This crate provides transformations over MIR, supporting analyses and validation helpers, and a
configurable pass manager. It operates on MIR supplied by callers rather than parsing source text.

## Current Behavior

The pass manager runs enabled constant folding and dead-code elimination until no further changes
are reported or the configured iteration limit is reached. Reference-count optimization uses
liveness results and a fresh escape-analysis state. At module scope, the pass manager repeats
function-local optimization if the inliner reports a nonzero call-site count.

The pass manager does not invoke [static single assignment (SSA) construction](src/passes/ssa.rs).
That separate pass inserts phi nodes and tracks definitions, but it does not rewrite loads or fill
in the incoming values for those nodes. The [SSA validator](src/validation/ssa_validator.rs) checks
repeated local assignments, phi placement, and predecessor agreement. It does not check whether
definitions dominate their uses.

Points-to propagation, parameter-escape summaries, and inlining body replacement also remain
unfinished. An inlining count does not establish that the callee body replaced a call site. Integer
power folding rejects negative exponents and narrows nonnegative exponents to 32 bits.

## Configuration and Usage

`OptimizerConfig` controls enabled passes, iteration limits, and inlining thresholds. It provides
presets for levels 0 through 3; level 2 is the default. `optimize_module` uses that default, while
`optimize_module_with_config` accepts an explicit configuration:

```rust
use typhon_mir::module::MIRModule;
use typhon_mir_optimizer::config::OptimizerConfig;
use typhon_mir_optimizer::error::OptimizerResult;

fn optimize(module: &mut MIRModule) -> OptimizerResult<()> {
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
