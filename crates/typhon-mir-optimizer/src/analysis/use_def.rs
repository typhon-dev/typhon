//! Use-def chain analysis.
//!
//! This module computes use-def chains, which map each use of a variable
//! to the set of definitions that may reach it.
use indexmap::IndexSet;
use rustc_hash::FxHashMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BasicBlockId, LocalId, MirOp};

/// A definition site in the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DefSite {
    /// Block containing the definition.
    pub block: BasicBlockId,
    /// Instruction index within the block.
    pub instr_index: usize,
    /// The variable being defined.
    pub local: LocalId,
}

/// Use-def chains for a function.
///
/// Maps each variable use to the set of definitions that may reach it.
#[derive(Debug, Clone)]
pub struct UseDefChains {
    /// Maps (block, instruction index, local) to set of defining instructions.
    uses: FxHashMap<(BasicBlockId, usize, LocalId), IndexSet<DefSite>>,
}

impl UseDefChains {
    /// Compute use-def chains for a function.
    ///
    /// This performs a simple intraprocedural analysis, tracking definitions
    /// and uses within each block.
    #[must_use]
    pub fn compute(func: &MirFunction) -> Self {
        let mut uses: FxHashMap<(BasicBlockId, usize, LocalId), IndexSet<DefSite>> =
            FxHashMap::default();

        // For each block, track which definitions reach each use
        for block in &func.blocks {
            let mut current_defs: FxHashMap<LocalId, DefSite> = FxHashMap::default();

            // Initialize with parameter definitions (entry block only)
            if block.id == func.blocks[0].id {
                record_parameter_definitions(func, block.id, &mut current_defs);
            }

            // Process instructions in order
            for (instr_idx, instr) in block.instrs.iter().enumerate() {
                record_instruction(instr.op(), instr_idx, block.id, &mut current_defs, &mut uses);
            }
        }

        Self { uses }
    }

    /// Check if a variable has exactly one definition reaching a use.
    ///
    /// This is useful for optimization passes that require single definitions.
    #[must_use]
    pub fn has_single_def(&self, block: BasicBlockId, instr_index: usize, local: LocalId) -> bool {
        self.reaching_defs(block, instr_index, local).len() == 1
    }

    /// Get the definitions that reach a use.
    ///
    /// Returns the set of definition sites that may reach the given use.
    #[must_use]
    pub fn reaching_defs(
        &self,
        block: BasicBlockId,
        instr_index: usize,
        local: LocalId,
    ) -> IndexSet<DefSite> {
        self.uses.get(&(block, instr_index, local)).cloned().unwrap_or_default()
    }

    /// Get the unique definition reaching a use, if there is exactly one.
    #[must_use]
    pub fn unique_def(
        &self,
        block: BasicBlockId,
        instr_index: usize,
        local: LocalId,
    ) -> Option<DefSite> {
        let defs = self.reaching_defs(block, instr_index, local);

        if defs.len() == 1 { defs.into_iter().next() } else { None }
    }
}

/// Only loads use locals directly. A value operand never reads a local by index.
fn record_instruction(
    instr: &MirOp,
    instr_idx: usize,
    block_id: BasicBlockId,
    current_defs: &mut FxHashMap<LocalId, DefSite>,
    uses: &mut FxHashMap<(BasicBlockId, usize, LocalId), IndexSet<DefSite>>,
) {
    match instr {
        MirOp::Store { local, .. } => {
            // This instruction defines the local
            current_defs.insert(*local, DefSite {
                block: block_id,
                instr_index: instr_idx,
                local: *local,
            });
        }
        MirOp::Load { local, .. } => {
            // Record use of the local being loaded
            if let Some(&def_site) = current_defs.get(local) {
                uses.entry((block_id, instr_idx, *local)).or_default().insert(def_site);
            }
        }
        _ => {
            // Other instructions don't use or define locals
        }
    }
}

/// Record parameter definitions in the entry block without changing instruction indexing.
fn record_parameter_definitions(
    func: &MirFunction,
    block: BasicBlockId,
    definitions: &mut FxHashMap<LocalId, DefSite>,
) {
    for param in &func.params {
        definitions.insert(param.local, DefSite { block, instr_index: 0, local: param.local });
    }
}

#[cfg(test)]
mod tests {
    use typhon_mir::block::BasicBlock;
    use typhon_mir::function::{MirFunction, MirLocal, MirParam};
    use typhon_mir::instr::{MirConst, MirInstr, Terminator, ValueId};
    use typhon_mir::types::MirType;
    use typhon_source::types::Span;

    use super::*;

    #[test]
    fn test_use_def_parameter() {
        let local = LocalId(0);
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![MirParam { name: "x".to_string(), local, ty: MirType::Int }],
            return_type: MirType::Int,
            locals: vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true }],
            blocks: vec![BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![MirInstr::value(ValueId(0), MirOp::Load { local, ty: MirType::Int })],
                terminator: Terminator::Return(Some(ValueId(0))),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![],
            }],
            captures: vec![],
            span: Span::default(),
        };
        let chains = UseDefChains::compute(&func);

        // The Load should see the parameter definition
        let defs = chains.reaching_defs(BasicBlockId(0), 0, local);

        assert_eq!(defs.len(), 1);

        let def = defs.into_iter().next().unwrap();

        assert_eq!(def.block, BasicBlockId(0));
        assert_eq!(def.instr_index, 0);
        assert_eq!(def.local, local);
    }

    #[test]
    fn test_use_def_simple() {
        let local = LocalId(0);
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![MirParam { name: "x".to_string(), local, ty: MirType::Int }],
            return_type: MirType::Int,
            locals: vec![MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true }],
            blocks: vec![BasicBlock {
                id: BasicBlockId(0),
                instrs: vec![
                    MirInstr::value(ValueId(0), MirOp::Const(MirConst::Int(42))),
                    MirInstr::effect(MirOp::Store { local, value: ValueId(0) }),
                    MirInstr::value(ValueId(1), MirOp::Load { local, ty: MirType::Int }),
                ],
                terminator: Terminator::Return(Some(ValueId(1))),
                landing_pad: None,
                predecessors: vec![],
                successors: vec![],
            }],
            captures: vec![],
            span: Span::default(),
        };
        let chains = UseDefChains::compute(&func);

        // Storing value zero does not read local zero.
        assert!(chains.reaching_defs(BasicBlockId(0), 1, local).is_empty());

        // The Load at instruction 2 should see the Store at instruction 1
        let defs = chains.reaching_defs(BasicBlockId(0), 2, local);

        assert_eq!(defs.len(), 1);
        assert_eq!(
            defs.into_iter().next(),
            Some(DefSite { block: BasicBlockId(0), instr_index: 1, local })
        );
    }
}
