//! Common test utilities for MIR optimizer tests.
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MIRFunction, MIRLocal, MIRParam};
use typhon_mir::instr::{BasicBlockID, LocalID, Terminator};
use typhon_mir::types::MIRType;
use typhon_source::types::Span;

/// Helper function to create an empty test function.
#[must_use]
pub fn create_empty_function(name: &str) -> MIRFunction {
    MIRFunction {
        name: name.to_string(),
        params: vec![],
        return_type: MIRType::Void,
        locals: vec![],
        blocks: vec![BasicBlock {
            id: BasicBlockID(0),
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
pub fn create_test_function(name: &str) -> MIRFunction {
    MIRFunction {
        name: name.to_string(),
        params: vec![MIRParam { name: "x".to_string(), ty: MIRType::Int, local: LocalID(0) }],
        return_type: MIRType::Int,
        locals: vec![MIRLocal { name: Some("x".to_string()), ty: MIRType::Int, mutable: true }],
        blocks: vec![BasicBlock {
            id: BasicBlockID(0),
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
