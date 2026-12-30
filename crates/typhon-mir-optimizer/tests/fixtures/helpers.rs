//! Common test utilities for MIR optimizer tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal, MirParam};
use typhon_mir::instr::{BasicBlockId, LocalId, Terminator};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

/// Helper function to create an empty test function.
#[must_use]
pub fn create_empty_function(name: &str) -> MirFunction {
    MirFunction {
        name: name.to_string(),
        params: vec![],
        return_type: MirType::Void,
        locals: vec![],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    }
}

/// Helper function to create a simple test function.
#[must_use]
pub fn create_test_function(name: &str) -> MirFunction {
    MirFunction {
        name: name.to_string(),
        params: vec![MirParam { name: "x".to_string(), ty: MirType::Int, local: LocalId(0) }],
        return_type: MirType::Int,
        locals: vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true }],
        blocks: vec![BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![],
            terminator: Terminator::Return(None),
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        }],
        captures: vec![],
        span: Span::default(),
    }
}
