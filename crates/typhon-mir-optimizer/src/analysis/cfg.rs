//! Control Flow Graph (CFG) analysis utilities.
//!
//! This module provides utilities for analyzing the control flow graph
//! of MIR functions, including predecessor/successor relationships,
//! reverse postorder traversal, and other graph properties.
use indexmap::IndexSet;
use rustc_hash::FxHashMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::BasicBlockId;

/// Control Flow Graph representation.
///
/// Provides efficient access to CFG properties like predecessors,
/// successors, and various traversal orders.
#[derive(Debug, Clone)]
pub struct ControlFlowGraph {
    /// Entry block ID
    pub entry: BasicBlockId,
    /// Map from block ID to its predecessors
    pub predecessors: FxHashMap<BasicBlockId, Vec<BasicBlockId>>,
    /// Blocks in reverse postorder (RPO)
    pub reverse_postorder: Vec<BasicBlockId>,
    /// Map from block ID to its successors
    pub successors: FxHashMap<BasicBlockId, Vec<BasicBlockId>>,
}

impl ControlFlowGraph {
    /// Compute CFG properties for a function.
    #[must_use]
    pub fn compute(func: &MirFunction) -> Self {
        if func.blocks.is_empty() {
            return Self {
                entry: BasicBlockId(0),
                predecessors: FxHashMap::default(),
                reverse_postorder: vec![],
                successors: FxHashMap::default(),
            };
        }

        let entry = func.blocks[0].id;

        // Build predecessor and successor maps from the function's blocks
        let mut predecessors = FxHashMap::default();
        let mut successors = FxHashMap::default();

        for block in &func.blocks {
            // Copy successor list from block
            successors.insert(block.id, block.successors.clone());

            // Copy predecessor list from block
            predecessors.insert(block.id, block.predecessors.clone());
        }

        // Compute reverse postorder
        let reverse_postorder = compute_reverse_postorder(entry, &successors);

        Self { entry, predecessors, reverse_postorder, successors }
    }

    /// Check if a block has multiple successors (is a branch point).
    #[must_use]
    pub fn is_branch_point(&self, block: BasicBlockId) -> bool {
        self.successors(block).len() >= 2
    }

    /// Check if a block has multiple predecessors (is a join point).
    #[must_use]
    pub fn is_join_point(&self, block: BasicBlockId) -> bool {
        self.predecessors(block).len() >= 2
    }

    /// Get blocks in postorder.
    ///
    /// Postorder is useful for backward dataflow analysis.
    #[must_use]
    pub fn postorder(&self) -> Vec<BasicBlockId> {
        let mut po = self.reverse_postorder.clone();

        po.reverse();

        po
    }

    /// Get predecessors of a block.
    #[must_use]
    pub fn predecessors(&self, block: BasicBlockId) -> &[BasicBlockId] {
        self.predecessors.get(&block).map_or(&[], |v| v.as_slice())
    }

    /// Get blocks in reverse postorder.
    ///
    /// RPO is useful for forward dataflow analysis as it processes
    /// a block after most of its predecessors.
    #[must_use]
    pub fn reverse_postorder(&self) -> &[BasicBlockId] {
        &self.reverse_postorder
    }

    /// Get successors of a block.
    #[must_use]
    pub fn successors(&self, block: BasicBlockId) -> &[BasicBlockId] {
        self.successors.get(&block).map_or(&[], |v| v.as_slice())
    }
}

/// Compute reverse postorder traversal of the CFG.
///
/// Reverse postorder visits blocks in an order such that each block
/// is visited after most of its predecessors, making it ideal for
/// forward dataflow analysis.
fn compute_reverse_postorder(
    entry: BasicBlockId,
    successors: &FxHashMap<BasicBlockId, Vec<BasicBlockId>>,
) -> Vec<BasicBlockId> {
    /// Recursive depth-first traversal for postorder computation.
    fn dfs(
        block: BasicBlockId,
        successors: &FxHashMap<BasicBlockId, Vec<BasicBlockId>>,
        visited: &mut IndexSet<BasicBlockId>,
        postorder: &mut Vec<BasicBlockId>,
    ) {
        if !visited.insert(block) {
            return;
        }

        // Visit all successors first
        if let Some(succs) = successors.get(&block) {
            for &succ in succs {
                dfs(succ, successors, visited, postorder);
            }
        }

        // Add this block after visiting successors (postorder)
        postorder.push(block);
    }

    let mut visited = IndexSet::new();
    let mut postorder = vec![];

    dfs(entry, successors, &mut visited, &mut postorder);

    // Reverse to get reverse postorder
    postorder.reverse();

    postorder
}

#[cfg(test)]
mod tests {
    use typhon_mir::block::BasicBlock;
    use typhon_mir::function::MirFunction;
    use typhon_mir::instr::{BasicBlockId, Terminator, ValueId};
    use typhon_mir::types::MirType;
    use typhon_source::types::Span;

    use super::*;

    #[test]
    fn test_cfg_branch() {
        // Branch CFG: 0 -> {1, 2}
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Void,
            locals: vec![],
            blocks: vec![
                BasicBlock {
                    id: BasicBlockId(0),
                    instrs: vec![],
                    terminator: Terminator::CondBranch {
                        condition: ValueId(0),
                        then_block: BasicBlockId(1),
                        else_block: BasicBlockId(2),
                    },
                    landing_pad: None,
                    predecessors: vec![],
                    successors: vec![BasicBlockId(1), BasicBlockId(2)],
                },
                BasicBlock {
                    id: BasicBlockId(1),
                    instrs: vec![],
                    terminator: Terminator::Return(None),
                    landing_pad: None,
                    predecessors: vec![BasicBlockId(0)],
                    successors: vec![],
                },
                BasicBlock {
                    id: BasicBlockId(2),
                    instrs: vec![],
                    terminator: Terminator::Return(None),
                    landing_pad: None,
                    predecessors: vec![BasicBlockId(0)],
                    successors: vec![],
                },
            ],
            captures: vec![],
            span: Span::default(),
        };
        let cfg = ControlFlowGraph::compute(&func);

        assert!(cfg.is_branch_point(BasicBlockId(0)));
        assert!(!cfg.is_join_point(BasicBlockId(1)));
        assert!(!cfg.is_join_point(BasicBlockId(2)));
    }

    #[test]
    fn test_cfg_join() {
        // Join CFG: {0, 1} -> 2
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Void,
            locals: vec![],
            blocks: vec![
                BasicBlock {
                    id: BasicBlockId(0),
                    instrs: vec![],
                    terminator: Terminator::Branch(BasicBlockId(2)),
                    landing_pad: None,
                    predecessors: vec![],
                    successors: vec![BasicBlockId(2)],
                },
                BasicBlock {
                    id: BasicBlockId(1),
                    instrs: vec![],
                    terminator: Terminator::Branch(BasicBlockId(2)),
                    landing_pad: None,
                    predecessors: vec![],
                    successors: vec![BasicBlockId(2)],
                },
                BasicBlock {
                    id: BasicBlockId(2),
                    instrs: vec![],
                    terminator: Terminator::Return(None),
                    landing_pad: None,
                    predecessors: vec![BasicBlockId(0), BasicBlockId(1)],
                    successors: vec![],
                },
            ],
            captures: vec![],
            span: Span::default(),
        };
        let cfg = ControlFlowGraph::compute(&func);

        assert!(cfg.is_join_point(BasicBlockId(2)));
        assert_eq!(cfg.predecessors(BasicBlockId(2)).len(), 2);
    }

    #[test]
    fn test_cfg_linear() {
        // Linear CFG: 0 -> 1 -> 2
        let func = MirFunction {
            name: "test".to_string(),
            params: vec![],
            return_type: MirType::Void,
            locals: vec![],
            blocks: vec![
                BasicBlock {
                    id: BasicBlockId(0),
                    instrs: vec![],
                    terminator: Terminator::Branch(BasicBlockId(1)),
                    landing_pad: None,
                    predecessors: vec![],
                    successors: vec![BasicBlockId(1)],
                },
                BasicBlock {
                    id: BasicBlockId(1),
                    instrs: vec![],
                    terminator: Terminator::Branch(BasicBlockId(2)),
                    landing_pad: None,
                    predecessors: vec![BasicBlockId(0)],
                    successors: vec![BasicBlockId(2)],
                },
                BasicBlock {
                    id: BasicBlockId(2),
                    instrs: vec![],
                    terminator: Terminator::Return(None),
                    landing_pad: None,
                    predecessors: vec![BasicBlockId(1)],
                    successors: vec![],
                },
            ],
            captures: vec![],
            span: Span::default(),
        };
        let cfg = ControlFlowGraph::compute(&func);

        assert_eq!(cfg.entry, BasicBlockId(0));
        assert_eq!(cfg.predecessors(BasicBlockId(0)), &[]);
        assert_eq!(cfg.predecessors(BasicBlockId(1)), &[BasicBlockId(0)]);
        assert_eq!(cfg.predecessors(BasicBlockId(2)), &[BasicBlockId(1)]);
        assert_eq!(cfg.successors(BasicBlockId(0)), &[BasicBlockId(1)]);
        assert_eq!(cfg.successors(BasicBlockId(1)), &[BasicBlockId(2)]);
        assert_eq!(cfg.successors(BasicBlockId(2)), &[]);
    }
}
