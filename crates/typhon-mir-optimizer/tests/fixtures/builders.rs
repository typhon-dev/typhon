//! MIR builder helpers for tests.
use rustc_hash::FxHashMap;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, MirInstr, Terminator};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;
use typhon_source::types::Span;

/// Helper to create a test function with given instructions.
#[must_use]
pub fn create_function_with_instrs(name: &str, instrs: Vec<MirInstr>) -> MirFunction {
    MirFunction {
        name: name.to_string(),
        params: vec![],
        return_type: MirType::Void,
        locals: vec![],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs,
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    }
}

/// Helper to create a test function with given instructions and custom terminator.
#[must_use]
pub fn create_function_with_instrs_and_terminator(
    name: &str,
    instrs: Vec<MirInstr>,
    terminator: Terminator,
) -> MirFunction {
    MirFunction {
        name: name.to_string(),
        params: vec![],
        return_type: MirType::Void,
        locals: vec![],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs,
            terminator,
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    }
}

/// Helper to create a module from a single function.
#[must_use]
pub fn create_module_with_function(func: MirFunction) -> MirModule {
    MirModule {
        name: "test_module".to_string(),
        functions: vec![func],
        globals: vec![],
        types: vec![],
        value_names: FxHashMap::default(),
    }
}
