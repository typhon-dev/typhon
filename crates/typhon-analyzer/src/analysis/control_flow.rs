//! Control flow graph construction and analysis.
//!
//! This module provides data structures and algorithms for building and analyzing
//! control flow graphs (CFGs) for functions. CFGs are used for definite assignment
//! checking, dead code detection, and other flow-sensitive analyses.

use rustc_hash::FxHashSet;
use typhon_ast::ast::Ast;
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::node::NodeId;
use typhon_ast::statements::{BreakStmt, ContinueStmt, ForStmt, IfStmt, ReturnStmt, WhileStmt};

/// Represents a basic block in a control flow graph.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    /// Whether this block ends with a terminator (return, break, continue, raise)
    pub has_terminator: bool,
    /// Unique identifier for this block
    pub id: usize,
    /// IDs of predecessor blocks
    pub predecessors: Vec<usize>,
    /// AST nodes (statements) in this block
    pub statements: Vec<NodeId>,
    /// IDs of successor blocks
    pub successors: Vec<usize>,
}

/// Control flow graph for a function.
#[derive(Debug, Clone)]
pub struct ControlFlowGraph {
    /// All basic blocks in the graph
    blocks: Vec<BasicBlock>,
    /// ID of the entry block
    entry_block: usize,
    /// IDs of exit blocks (blocks that end the function)
    exit_blocks: Vec<usize>,
    /// Set of reachable block IDs (computed lazily)
    reachable: Option<FxHashSet<usize>>,
}

impl ControlFlowGraph {
    /// Builds a CFG from a function's AST.
    ///
    /// This method constructs a control flow graph by analyzing the function's body,
    /// creating basic blocks for sequential code, branches, and loops.
    #[must_use]
    pub fn build_from_function(ast: &Ast, func_id: NodeId) -> Self {
        let mut cfg = Self::new();
        let entry_block = cfg.add_block();

        cfg.entry_block = entry_block;

        // Get function declaration
        let Ok(func) = ast.get_as::<FunctionDecl>(func_id) else {
            return cfg;
        };

        // Build CFG from function body
        let mut current_block = entry_block;
        let mut loop_stack: Vec<(usize, usize)> = vec![]; // (condition_block, after_block)

        for stmt_id in &func.body {
            current_block = cfg.process_statement(ast, *stmt_id, current_block, &mut loop_stack);
        }

        cfg
    }

    /// Creates a new empty CFG.
    #[must_use]
    pub const fn new() -> Self {
        Self { blocks: vec![], entry_block: 0, exit_blocks: vec![], reachable: None }
    }

    /// Adds a new basic block and returns its ID.
    pub fn add_block(&mut self) -> usize {
        let id = self.blocks.len();

        self.blocks.push(BasicBlock {
            has_terminator: false,
            id,
            predecessors: vec![],
            statements: vec![],
            successors: vec![],
        });

        id
    }

    /// Adds an edge from one block to another.
    pub fn add_edge(&mut self, from: usize, to: usize) {
        if let Some(from_block) = self.blocks.get_mut(from)
            && !from_block.successors.contains(&to)
        {
            from_block.successors.push(to);
        }

        if let Some(to_block) = self.blocks.get_mut(to)
            && !to_block.predecessors.contains(&from)
        {
            to_block.predecessors.push(from);
        }
    }

    /// Checks that a return is reachable and no reachable path falls off the function.
    ///
    /// A loop backedge is not a fallthrough. Check the loop's exits, including the
    /// zero-iteration path, without trying to prove that the loop terminates.
    #[must_use]
    pub fn all_paths_reach_exit(&self) -> bool {
        if self.exit_blocks.is_empty() {
            return false;
        }

        let returns: FxHashSet<_> = self.exit_blocks.iter().copied().collect();
        let reachable = self.find_reachable();

        !returns.is_disjoint(&reachable)
            && reachable.iter().all(|&id| {
                returns.contains(&id)
                    || self.blocks.get(id).is_some_and(|block| !block.successors.is_empty())
            })
    }

    /// Gets all blocks.
    #[must_use]
    pub fn blocks(&self) -> &[BasicBlock] {
        &self.blocks
    }

    /// Computes and returns the set of reachable blocks from entry.
    ///
    /// Uses depth-first search to find all blocks reachable from the entry block.
    pub fn compute_reachable(&mut self) -> &FxHashSet<usize> {
        if self.reachable.is_none() {
            self.reachable = Some(self.find_reachable());
        }

        // The cache is initialized immediately above.
        self.reachable.as_ref().unwrap_or_else(|| unreachable!())
    }

    /// Creates basic blocks for a loop structure.
    fn create_loop_blocks(&mut self, current_block: usize) -> (usize, usize, usize) {
        let loop_cond = self.add_block();
        let loop_body = self.add_block();
        let loop_exit = self.add_block();

        self.add_edge(current_block, loop_cond);
        self.add_edge(loop_cond, loop_body);

        (loop_cond, loop_body, loop_exit)
    }

    /// Gets the entry block.
    #[must_use]
    pub fn entry_block(&self) -> &BasicBlock {
        &self.blocks[self.entry_block]
    }

    /// Gets exit blocks.
    #[must_use]
    pub fn exit_blocks(&self) -> &[usize] {
        &self.exit_blocks
    }

    /// Finds reachable blocks without changing the cached result.
    pub(super) fn find_reachable(&self) -> FxHashSet<usize> {
        let mut reachable = FxHashSet::default();
        let mut stack = vec![self.entry_block];

        while let Some(block_id) = stack.pop() {
            if !reachable.insert(block_id) {
                continue;
            }

            let Some(block) = self.blocks.get(block_id) else {
                continue;
            };

            stack.extend(block.successors.iter().filter(|id| !reachable.contains(id)));
        }

        reachable
    }

    /// Gets a block by ID.
    #[must_use]
    pub fn get_block(&self, id: usize) -> Option<&BasicBlock> {
        self.blocks.get(id)
    }

    /// Distinguish a real fallthrough from a jump with no valid target in erroneous code.
    pub(crate) fn has_reachable_fallthrough(&self) -> bool {
        self.find_reachable().into_iter().any(|id| {
            self.blocks
                .get(id)
                .is_some_and(|block| !block.has_terminator && block.successors.is_empty())
        })
    }

    /// Returns true if the given block is reachable from entry.
    pub fn is_reachable(&mut self, block_id: usize) -> bool {
        self.compute_reachable().contains(&block_id)
    }

    /// Processes a body of statements.
    fn process_body(
        &mut self,
        ast: &Ast,
        body: &[NodeId],
        start_block: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        let mut current = start_block;

        for stmt in body {
            current = self.process_statement(ast, *stmt, current, loop_stack);
        }

        current
    }

    /// Processes a break statement.
    fn process_break(
        &mut self,
        stmt_id: NodeId,
        current_block: usize,
        loop_stack: &[(usize, usize)],
    ) -> usize {
        if let Some(block) = self.blocks.get_mut(current_block) {
            block.statements.push(stmt_id);
            block.has_terminator = true;
        }

        if let Some((_loop_cond, loop_exit)) = loop_stack.last() {
            self.add_edge(current_block, *loop_exit);
        }

        self.add_block()
    }

    /// Processes a continue statement.
    fn process_continue(
        &mut self,
        stmt_id: NodeId,
        current_block: usize,
        loop_stack: &[(usize, usize)],
    ) -> usize {
        if let Some(block) = self.blocks.get_mut(current_block) {
            block.statements.push(stmt_id);
            block.has_terminator = true;
        }

        if let Some((loop_cond, _loop_exit)) = loop_stack.last() {
            self.add_edge(current_block, *loop_cond);
        }

        self.add_block()
    }

    /// Processes an elif branch.
    fn process_elif(
        &mut self,
        ast: &Ast,
        elif_cond: NodeId,
        elif_body: &[NodeId],
        prev_else_block: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> (usize, usize) {
        let elif_block = self.add_block();

        self.add_edge(prev_else_block, elif_block);

        if let Some(block) = self.blocks.get_mut(elif_block) {
            block.statements.push(elif_cond);
        }

        let elif_then = self.add_block();

        self.add_edge(elif_block, elif_then);

        let elif_exit = self.process_body(ast, elif_body, elif_then, loop_stack);

        (elif_exit, elif_block)
    }

    /// Processes else branch and creates merge block.
    fn process_else_and_merge(
        &mut self,
        ast: &Ast,
        if_stmt: &IfStmt,
        prev_else_block: usize,
        elif_exit_blocks: Vec<usize>,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        let merge_block = self.add_block();

        if let Some(else_body) = &if_stmt.else_body {
            let else_block = self.add_block();

            self.add_edge(prev_else_block, else_block);

            let else_exit = self.process_body(ast, else_body, else_block, loop_stack);

            if let Some(block) = self.blocks.get(else_exit)
                && !block.has_terminator
            {
                self.add_edge(else_exit, merge_block);
            }
        } else {
            self.add_edge(prev_else_block, merge_block);
        }

        // Connect all branch exits to merge
        for exit in elif_exit_blocks {
            if let Some(block) = self.blocks.get(exit)
                && !block.has_terminator
            {
                self.add_edge(exit, merge_block);
            }
        }

        merge_block
    }

    /// Processes a for loop.
    fn process_for(
        &mut self,
        ast: &Ast,
        for_stmt: &ForStmt,
        current_block: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        let (loop_cond, loop_body, loop_exit) = self.create_loop_blocks(current_block);

        if let Some(block) = self.blocks.get_mut(loop_cond) {
            block.statements.push(for_stmt.iter);
        }

        loop_stack.push((loop_cond, loop_exit));

        let body_exit = self.process_body(ast, &for_stmt.body, loop_body, loop_stack);

        if let Some(block) = self.blocks.get(body_exit)
            && !block.has_terminator
        {
            self.add_edge(body_exit, loop_cond);
        }

        self.process_loop_else(ast, for_stmt.else_body.as_deref(), loop_cond, loop_exit, loop_stack)
    }

    /// Processes an if statement with elif and else branches.
    fn process_if(
        &mut self,
        ast: &Ast,
        stmt_id: NodeId,
        if_stmt: &IfStmt,
        current_block: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        if let Some(block) = self.blocks.get_mut(current_block) {
            block.statements.push(stmt_id);
        }

        // Process then branch
        let then_block = self.add_block();

        self.add_edge(current_block, then_block);

        let then_exit = self.process_body(ast, &if_stmt.body, then_block, loop_stack);

        // Process elif branches
        let mut elif_exit_blocks = vec![then_exit];
        let mut prev_else_block = current_block;

        for (elif_cond, elif_body) in &if_stmt.elif_branches {
            let (elif_exit, next_else_block) =
                self.process_elif(ast, *elif_cond, elif_body, prev_else_block, loop_stack);

            elif_exit_blocks.push(elif_exit);
            prev_else_block = next_else_block;
        }

        // Process else branch and create merge block
        self.process_else_and_merge(ast, if_stmt, prev_else_block, elif_exit_blocks, loop_stack)
    }

    /// Processes the else clause of a loop.
    fn process_loop_else(
        &mut self,
        ast: &Ast,
        else_body: Option<&[NodeId]>,
        loop_cond: usize,
        loop_exit: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        let _ = loop_stack.pop();

        // Only normal exhaustion enters `else`. A `break` already targets loop_exit.
        let normal_exit = else_body.map_or(loop_cond, |else_stmts| {
            let else_block = self.add_block();

            self.add_edge(loop_cond, else_block);

            self.process_body(ast, else_stmts, else_block, loop_stack)
        });

        self.add_edge(normal_exit, loop_exit);

        loop_exit
    }

    /// Processes a return statement.
    fn process_return(&mut self, stmt_id: NodeId, current_block: usize) -> usize {
        if let Some(block) = self.blocks.get_mut(current_block) {
            block.statements.push(stmt_id);
            block.has_terminator = true;
        }

        self.exit_blocks.push(current_block);

        self.add_block()
    }

    /// Processes a single statement and updates the CFG accordingly.
    fn process_statement(
        &mut self,
        ast: &Ast,
        stmt_id: NodeId,
        current_block: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        // Try to get statement as different types
        if ast.get_as::<ReturnStmt>(stmt_id).is_ok() {
            Self::process_return(self, stmt_id, current_block)
        } else if ast.get_as::<BreakStmt>(stmt_id).is_ok() {
            Self::process_break(self, stmt_id, current_block, loop_stack)
        } else if ast.get_as::<ContinueStmt>(stmt_id).is_ok() {
            Self::process_continue(self, stmt_id, current_block, loop_stack)
        } else if let Ok(if_stmt) = ast.get_as::<IfStmt>(stmt_id) {
            self.process_if(ast, stmt_id, if_stmt, current_block, loop_stack)
        } else if let Ok(while_stmt) = ast.get_as::<WhileStmt>(stmt_id) {
            self.process_while(ast, while_stmt, current_block, loop_stack)
        } else if let Ok(for_stmt) = ast.get_as::<ForStmt>(stmt_id) {
            self.process_for(ast, for_stmt, current_block, loop_stack)
        } else {
            // Regular statement - add to current block
            if let Some(block) = self.blocks.get_mut(current_block) {
                block.statements.push(stmt_id);
            }

            current_block
        }
    }

    /// Processes a while loop.
    fn process_while(
        &mut self,
        ast: &Ast,
        while_stmt: &WhileStmt,
        current_block: usize,
        loop_stack: &mut Vec<(usize, usize)>,
    ) -> usize {
        let (loop_cond, loop_body, loop_exit) = self.create_loop_blocks(current_block);

        if let Some(block) = self.blocks.get_mut(loop_cond) {
            block.statements.push(while_stmt.test);
        }

        loop_stack.push((loop_cond, loop_exit));

        let body_exit = self.process_body(ast, &while_stmt.body, loop_body, loop_stack);

        if let Some(block) = self.blocks.get(body_exit)
            && !block.has_terminator
        {
            self.add_edge(body_exit, loop_cond);
        }

        self.process_loop_else(
            ast,
            while_stmt.else_body.as_deref(),
            loop_cond,
            loop_exit,
            loop_stack,
        )
    }
}

impl Default for ControlFlowGraph {
    fn default() -> Self {
        Self::new()
    }
}
