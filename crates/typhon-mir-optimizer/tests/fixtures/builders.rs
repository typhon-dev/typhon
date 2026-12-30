//! MIR inputs for optimizer tests.
use rustc_hash::FxHashMap;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal, MirParam};
use typhon_mir::instr::{BasicBlockId, LocalId, MirInstr, Terminator};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;
use typhon_source::types::Span;

/// Builds MIR inputs for individual optimization passes.
#[derive(Clone, Copy, Debug)]
pub struct OptimizationFixture {
    module_name: &'static str,
    span: Span,
}

impl OptimizationFixture {
    /// Build a void function with an empty entry block.
    #[must_use]
    pub fn create_empty_function(&self, name: &str) -> MirFunction {
        self.create_function_with_instrs(name, vec![])
    }

    /// Build a single block that returns without a value.
    #[must_use]
    pub fn create_function_with_instrs(&self, name: &str, instrs: Vec<MirInstr>) -> MirFunction {
        self.create_function_with_instrs_and_terminator(name, instrs, Terminator::Return(None))
    }

    /// Build a single block with the supplied instructions and terminator.
    #[must_use]
    pub fn create_function_with_instrs_and_terminator(
        &self,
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
            span: self.span,
        }
    }

    /// Wrap one function in a module.
    #[must_use]
    pub fn create_module_with_function(&self, func: MirFunction) -> MirModule {
        MirModule {
            name: self.module_name.to_string(),
            functions: vec![func],
            globals: vec![],
            types: vec![],
            value_names: FxHashMap::default(),
        }
    }

    /// Build an SSA input with one mutable integer parameter.
    #[must_use]
    pub fn create_test_function(&self, name: &str) -> MirFunction {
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
            span: self.span,
        }
    }

    /// Build the integer function used for control-flow analysis.
    #[must_use]
    pub fn integer_function(&self, blocks: Vec<BasicBlock>) -> MirFunction {
        MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Int,
            locals: vec![],
            blocks,
            captures: vec![],
            span: self.span,
        }
    }
}

/// Provide MIR operations without running earlier compiler stages.
#[rstest::fixture]
pub fn optimization() -> OptimizationFixture {
    OptimizationFixture { span: Span::default(), module_name: "test_module" }
}
