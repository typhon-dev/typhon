//! Function Representation
//!
//! This module defines the function representation in MIR, including parameters,
//! local variables, and captured variables for closures.

use typhon_source::types::Span;

use crate::block::BasicBlock;
use crate::instr::LocalId;
use crate::types::MirType;

/// Captured variable (for closures)
#[derive(Debug, Clone)]
pub struct MirCapture {
    pub name: String,
    pub source_local: LocalId,
    pub ty: MirType,
}

/// MIR function
#[derive(Debug, Clone)]
pub struct MirFunction {
    /// Basic blocks (entry block is always `blocks[0]`)
    pub blocks: Vec<BasicBlock>,
    /// Captured variables (if this is a closure)
    pub captures: Vec<MirCapture>,
    /// Local variables
    pub locals: Vec<MirLocal>,
    /// Function name
    pub name: String,
    /// Parameters
    pub params: Vec<MirParam>,
    /// Return type
    pub return_type: MirType,
    /// Source location
    pub span: Span,
}

/// Local variable
#[derive(Debug, Clone)]
pub struct MirLocal {
    pub mutable: bool,
    pub name: Option<String>,
    pub ty: MirType,
}

/// Function parameter
#[derive(Debug, Clone)]
pub struct MirParam {
    pub local: LocalId,
    pub name: String,
    pub ty: MirType,
}
