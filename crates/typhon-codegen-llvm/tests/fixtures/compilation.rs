//! MIR inputs for testing LLVM IR and object file emission without running earlier stages.

use rustc_hash::FxHashMap;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, MirConst, MirInstr, Terminator, ValueId};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;
use typhon_source::types::Span;

/// Builds a parameterless function with the supplied control flow.
#[must_use]
pub fn function(name: &str, return_type: MirType, blocks: Vec<BasicBlock>) -> MirFunction {
    MirFunction {
        name: name.to_string(),
        params: vec![],
        return_type,
        locals: vec![],
        blocks,
        captures: vec![],
        span: Span::default(),
    }
}

/// Starts an empty block, defaulting to the function entry.
#[rstest::fixture]
pub fn block(#[default(0)] id: u32) -> BasicBlock {
    BasicBlock {
        id: BasicBlockId(id),
        instrs: vec![],
        terminator: Terminator::Unreachable,
        landing_pad: None,
        predecessors: vec![],
        successors: vec![],
    }
}

/// Returns an integer constant from a single entry block.
#[rstest::fixture]
pub fn constant_function(
    #[default("constant_func")] name: &str,
    #[default(42)] value: i64,
    mut block: BasicBlock,
) -> MirFunction {
    block.instrs.push(MirInstr::Const(MirConst::Int(value)));
    block.terminator = Terminator::Return(Some(ValueId(0)));

    function(name, MirType::Int, vec![block])
}

/// Returns immediately without producing a value.
#[rstest::fixture]
pub fn empty_function(#[default("test_func")] name: &str, mut block: BasicBlock) -> MirFunction {
    block.terminator = Terminator::Return(None);

    function(name, MirType::Void, vec![block])
}

/// Starts a named module with no functions, globals, types or value names.
#[rstest::fixture]
pub fn module(#[default("test_module")] name: &str) -> MirModule {
    MirModule {
        name: name.to_string(),
        functions: vec![],
        globals: vec![],
        types: vec![],
        value_names: FxHashMap::default(),
    }
}
