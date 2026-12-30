//! Dominance analysis for SSA construction.
//!
//! This module implements dominance tree and dominance frontier computation
//! using the Lengauer-Tarjan algorithm via petgraph.
use indexmap::{IndexMap, IndexSet};
use petgraph::algo::dominators::simple_fast;
use petgraph::graph::{DiGraph, NodeIndex};
use rustc_hash::FxHashMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::BasicBlockId;

/// Dominance frontiers for SSA construction.
#[derive(Debug, Clone)]
pub struct DominanceFrontiers {
    /// Dominance frontier for each block.
    /// `frontiers[block]` is the set of blocks in the dominance frontier of `block`.
    frontiers: IndexMap<BasicBlockId, IndexSet<BasicBlockId>>,
}

impl DominanceFrontiers {
    /// Compute dominance frontiers from a dominance tree.
    ///
    /// The dominance frontier of a block X is the set of blocks Y such that:
    /// - X dominates a predecessor of Y
    /// - X does not strictly dominate Y
    #[must_use]
    pub fn compute(func: &MirFunction, dom_tree: &DominatorTree) -> Self {
        let mut frontiers: IndexMap<BasicBlockId, IndexSet<BasicBlockId>> = IndexMap::new();

        // Initialize empty frontier for each block
        for block in &func.blocks {
            frontiers.insert(block.id, IndexSet::new());
        }

        // For each block Y with predecessors
        for block in &func.blocks {
            if block.predecessors.len() < 2 {
                continue;
            }

            Self::add_join_frontiers(block.id, &block.predecessors, dom_tree, &mut frontiers);
        }

        Self { frontiers }
    }

    /// Get the dominance frontier of a block.
    ///
    /// Returns an empty set if the block has no dominance frontier.
    #[must_use]
    pub fn frontier(&self, block: BasicBlockId) -> IndexSet<BasicBlockId> {
        self.frontiers.get(&block).cloned().unwrap_or_default()
    }

    /// Get iterated dominance frontier for a set of blocks.
    ///
    /// This is the fixpoint of repeatedly taking dominance frontiers.
    #[must_use]
    pub fn iterated_frontier(&self, blocks: &IndexSet<BasicBlockId>) -> IndexSet<BasicBlockId> {
        let mut result = IndexSet::new();
        let mut worklist: Vec<BasicBlockId> = blocks.iter().copied().collect();

        while let Some(block) = worklist.pop() {
            worklist.extend(self.frontier(block).into_iter().filter(|id| result.insert(*id)));
        }

        result
    }

    fn add_join_frontiers(
        join_block: BasicBlockId,
        predecessors: &[BasicBlockId],
        dom_tree: &DominatorTree,
        frontiers: &mut IndexMap<BasicBlockId, IndexSet<BasicBlockId>>,
    ) {
        for &pred_id in predecessors {
            Self::add_predecessor_frontier(join_block, pred_id, dom_tree, frontiers);
        }
    }

    fn add_predecessor_frontier(
        join_block: BasicBlockId,
        mut runner: BasicBlockId,
        dom_tree: &DominatorTree,
        frontiers: &mut IndexMap<BasicBlockId, IndexSet<BasicBlockId>>,
    ) {
        let Some(join_idom) = dom_tree.immediate_dominator(join_block) else {
            return;
        };

        loop {
            frontiers.entry(runner).or_default().insert(join_block);

            if runner == join_idom {
                return;
            }

            let Some(runner_idom) = dom_tree.immediate_dominator(runner) else {
                return;
            };

            runner = runner_idom;
        }
    }
}

/// Dominance tree computed using Lengauer-Tarjan algorithm.
#[derive(Debug, Clone)]
pub struct DominatorTree {
    /// All dominators for each block (transitive closure).
    all_doms: IndexMap<BasicBlockId, IndexSet<BasicBlockId>>,
    /// Immediate dominators for each block.
    /// `idom[block]` is the immediate dominator of `block`, or `None` for the entry block.
    idom: IndexMap<BasicBlockId, Option<BasicBlockId>>,
}

impl DominatorTree {
    /// Compute dominance tree for a function.
    ///
    /// Uses the Lengauer-Tarjan algorithm via petgraph for efficient dominance computation.
    #[must_use]
    pub fn compute(func: &MirFunction) -> Self {
        if func.blocks.is_empty() {
            return Self { idom: IndexMap::new(), all_doms: IndexMap::new() };
        }

        // Build CFG graph for petgraph
        let mut graph = DiGraph::new();
        let mut block_to_node: FxHashMap<BasicBlockId, NodeIndex> = FxHashMap::default();
        let mut node_to_block: FxHashMap<NodeIndex, BasicBlockId> = FxHashMap::default();

        // Create nodes for all blocks
        for block in &func.blocks {
            let node = graph.add_node(block.id);

            block_to_node.insert(block.id, node);
            node_to_block.insert(node, block.id);
        }

        // Add edges for control flow
        for block in &func.blocks {
            let from_node = block_to_node[&block.id];

            for &to_node in block.successors.iter().filter_map(|id| block_to_node.get(id)) {
                graph.add_edge(from_node, to_node, ());
            }
        }

        // Entry block is always blocks[0]
        let entry_node = block_to_node[&func.blocks[0].id];

        // Compute dominators using petgraph
        let dominators = simple_fast(&graph, entry_node);

        // Build immediate dominator map
        let mut idom = IndexMap::new();
        let mut all_doms = IndexMap::new();

        for block in &func.blocks {
            let node = block_to_node[&block.id];

            // Entry blocks have no immediate dominator; preserve the self-dominator case.
            let parent = dominators
                .immediate_dominator(node)
                .filter(|&parent| parent != node)
                .map(|parent| node_to_block[&parent]);

            idom.insert(block.id, parent);

            // Compute all dominators (walk up the idom chain)
            let mut doms = IndexSet::new();
            let mut current = block.id;

            doms.insert(current); // Block dominates itself

            while let Some(Some(dom_id)) = idom.get(&current) {
                doms.insert(*dom_id);
                current = *dom_id;
            }

            all_doms.insert(block.id, doms);
        }

        Self { all_doms, idom }
    }

    /// Get all blocks that this block dominates (including itself).
    #[must_use]
    pub fn dominated_by(&self, block: BasicBlockId) -> IndexSet<BasicBlockId> {
        let mut dominated = IndexSet::new();

        for (bid, doms) in &self.all_doms {
            if doms.contains(&block) {
                dominated.insert(*bid);
            }
        }

        dominated
    }

    /// Check if block `a` dominates block `b`.
    ///
    /// A block dominates another if all paths from entry to the dominated block
    /// pass through the dominating block.
    #[must_use]
    pub fn dominates(&self, a: BasicBlockId, b: BasicBlockId) -> bool {
        self.all_doms.get(&b).is_some_and(|doms| doms.contains(&a))
    }

    /// Get the immediate dominator of a block.
    ///
    /// Returns None for the entry block.
    #[must_use]
    pub fn immediate_dominator(&self, block: BasicBlockId) -> Option<BasicBlockId> {
        self.idom.get(&block).copied().flatten()
    }
}
