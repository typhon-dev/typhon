# typhon-mir-optimizer

MIR optimization passes for the Typhon compiler.

This crate provides transformations over MIR, supporting analyses and validation helpers, and a
configurable pass manager. It operates on MIR supplied by callers rather than parsing source text.

## Current Behavior

The pass manager runs enabled constant folding and dead-code elimination until no further changes
are reported or the configured iteration limit is reached. Reference-count optimization uses
liveness results and escape-analysis state. At module scope, enabled function inlining is followed
by another round of function-local optimization when call sites were inlined.

SSA construction routines are available separately; the pass manager does not currently invoke them.
Phi-to-local mapping, phi operand updates, points-to propagation, parameter-escape summaries, and
inlining body replacement remain unfinished. Their bookkeeping is retained rather than completed or
removed during lint remediation. Integer power folding currently rejects negative exponents and
narrows nonnegative exponents to 32 bits; changing that behavior needs a separate decision. The
presence of a transformation or validation helper does not establish its correctness for every MIR
input, nor does it establish a measured performance improvement.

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
