//! MIR inputs for testing LLVM IR and object file emission without running earlier stages.

use rustc_hash::FxHashMap;
use typhon_mir::block::BasicBlock;
use typhon_mir::function::{MirFunction, MirLocal, MirParam};
use typhon_mir::instr::{BasicBlockId, LocalId, MirConst, MirInstr, MirOp, Terminator, ValueId};
use typhon_mir::module::MirModule;
use typhon_mir::types::MirType;
use typhon_source::types::Span;

/// Assembles MIR inputs for LLVM translation.
#[derive(Debug)]
pub struct MirInputFixture {
    empty_block: BasicBlock,
    span: Span,
}

impl MirInputFixture {
    /// Helper to create a basic block with the given ID.
    #[must_use]
    pub fn create_block(&self, id: BasicBlockId) -> BasicBlock {
        BasicBlock { id, ..self.empty_block.clone() }
    }

    /// Build a function with parameters numbered in declaration order.
    ///
    /// # Panics
    /// Panics if a parameter index exceeds the MIR local ID range.
    #[must_use]
    pub fn create_test_function(
        &self,
        name: &str,
        params: Vec<(&str, MirType)>,
        return_type: MirType,
        locals: Vec<MirLocal>,
        blocks: Vec<BasicBlock>,
    ) -> MirFunction {
        let mir_params = params
            .into_iter()
            .enumerate()
            .map(|(idx, (name, ty))| MirParam {
                name: name.to_string(),
                ty,
                local: LocalId(
                    u32::try_from(idx).expect("Test parameter index fits in a MIR local ID"),
                ),
            })
            .collect();

        MirFunction {
            name: name.to_string(),
            params: mir_params,
            return_type,
            locals,
            blocks,
            captures: vec![],
            span: self.span,
        }
    }

    /// Builds a parameterless function with the supplied control flow.
    #[must_use]
    pub fn function(
        &self,
        name: &str,
        return_type: MirType,
        blocks: Vec<BasicBlock>,
    ) -> MirFunction {
        self.create_test_function(name, vec![], return_type, vec![], blocks)
    }
}

/// Starts an empty block, defaulting to the function entry.
#[rstest::fixture]
pub fn basic_block(#[default(0)] id: u32, mir_input: MirInputFixture) -> BasicBlock {
    mir_input.create_block(BasicBlockId(id))
}

/// Return an integer when supplied, otherwise return without a value.
#[rstest::fixture]
pub fn mir_function(
    #[default("test_func")] name: &str,
    #[default(None)] value: Option<i64>,
    mut basic_block: BasicBlock,
    mir_input: MirInputFixture,
) -> MirFunction {
    let return_type = if let Some(value) = value {
        basic_block.instrs.push(MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(value))));
        basic_block.terminator = Terminator::Return(Some(ValueId(0)));

        MirType::Int
    } else {
        basic_block.terminator = Terminator::Return(None);

        MirType::Void
    };

    mir_input.function(name, return_type, vec![basic_block])
}

/// Provide a builder for custom MIR control flow.
#[rstest::fixture]
pub fn mir_input() -> MirInputFixture {
    MirInputFixture {
        span: Span::default(),
        empty_block: BasicBlock {
            id: BasicBlockId(0),
            instrs: vec![],
            terminator: Terminator::Unreachable,
            landing_pad: None,
            predecessors: vec![],
            successors: vec![],
        },
    }
}

/// Starts a named module with no functions, globals, types or value names.
#[rstest::fixture]
pub fn mir_module(#[default("test_module")] name: &str) -> MirModule {
    MirModule {
        name: name.to_string(),
        functions: vec![],
        globals: vec![],
        types: vec![],
        value_names: FxHashMap::default(),
    }
}
