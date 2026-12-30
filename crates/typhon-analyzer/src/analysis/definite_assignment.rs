//! Definite assignment analysis for variables.
//!
//! This module implements dataflow analysis to track which variables are definitely
//! assigned before use. This helps catch use-before-assignment errors.

use std::mem;

use rustc_hash::{FxHashMap, FxHashSet};
use typhon_ast::ast::Ast;
use typhon_ast::declarations::{FunctionDecl, VariableDecl};
use typhon_ast::expressions::{AssignmentExpr, VariableExpr};
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AstNode, NodeId, NodeKind};
use typhon_ast::statements::{AssignmentStmt, AugmentedAssignmentStmt, ForStmt, IfStmt, WhileStmt};

use super::{BasicBlock, ControlFlowGraph};
use crate::error::SemanticError;
use crate::symbol::{BUILTINS, Scope, ScopeKind, SymbolKind, SymbolTable};

/// Tracks definitely-assigned variables through control flow.
#[derive(Debug)]
pub struct DefiniteAssignmentAnalyzer<'ctx> {
    /// Variables assigned in each block
    block_gen: FxHashMap<usize, FxHashSet<String>>,
    /// Definitely-assigned variables at the start of each block
    ///
    /// Map: `block_id` -> set of variable names
    block_in: FxHashMap<usize, FxHashSet<String>>,
    /// Definitely-assigned variables at the end of each block
    block_out: FxHashMap<usize, FxHashSet<String>>,
    /// The control flow graph
    cfg: &'ctx ControlFlowGraph,
    /// Collected errors
    errors: Vec<SemanticError>,
    /// The function and its enclosing module, only for direct module members.
    scopes: Option<(&'ctx Scope, &'ctx Scope)>,
}

impl<'ctx> DefiniteAssignmentAnalyzer<'ctx> {
    /// Creates a new analyzer for the given CFG.
    #[must_use]
    pub fn new(cfg: &'ctx ControlFlowGraph) -> Self {
        Self {
            cfg,
            block_in: FxHashMap::default(),
            block_out: FxHashMap::default(),
            block_gen: FxHashMap::default(),
            errors: vec![],
            scopes: None,
        }
    }

    /// Use the scopes already resolved by symbol collection without making all globals locals.
    pub(crate) fn new_with_symbols(
        cfg: &'ctx ControlFlowGraph,
        symbols: &'ctx SymbolTable,
        function: NodeId,
    ) -> Self {
        let scopes = symbols
            .get_node_scope(function)
            .and_then(|id| symbols.get_scope(id))
            .and_then(|local| Some((local, symbols.get_scope(local.parent?)?)))
            .filter(|(_, parent)| parent.kind == ScopeKind::Module);

        Self { scopes, ..Self::new(cfg) }
    }

    /// Analyzes the CFG and returns any definite assignment errors.
    ///
    /// ## Errors
    ///
    /// Returns collected errors if any variables are used before assignment.
    pub fn analyze(&mut self, ast: &Ast, func_id: NodeId) -> Result<(), Vec<SemanticError>> {
        // Initialize entry block with function parameters
        self.initialize_parameters(ast, func_id);

        // Collect for-loop targets and add them to appropriate blocks
        self.collect_loop_targets(ast, func_id);

        // Dead blocks can still have outgoing edges, e.g. a backedge after `continue`.
        // Never give them an OUT set to intersect with live predecessors. Keep CFG order
        // for stable diagnostics and leave the dead blocks in place for warning generation.
        let reachable = self.cfg.find_reachable();
        let blocks: Vec<_> =
            self.cfg.blocks().iter().filter(|block| reachable.contains(&block.id)).collect();

        for block in &blocks {
            self.compute_gen_set(block.id, ast);
        }

        self.compute_dataflow(&blocks);
        self.validate_uses(ast, &blocks);

        // Return errors if any were collected
        if !self.errors.is_empty() {
            return Err(mem::take(&mut self.errors));
        }

        Ok(())
    }

    /// Intersects available predecessor outputs, preserving the initialized entry input.
    fn block_input(&self, block: &BasicBlock, entry_id: usize) -> FxHashSet<String> {
        if block.id == entry_id {
            return self.block_in.get(&block.id).cloned().unwrap_or_default();
        }

        let mut in_set: Option<FxHashSet<String>> = None;

        for &pred_id in &block.predecessors {
            let Some(pred_out) = self.block_out.get(&pred_id) else {
                continue;
            };

            if let Some(current) = &mut in_set {
                current.retain(|var| pred_out.contains(var));
            } else {
                in_set = Some(pred_out.clone());
            }
        }

        in_set.unwrap_or_default()
    }

    /// Checks a for-loop iterable, body and else clause with their original assignment sets.
    fn check_loop_uses(&mut self, for_stmt: &ForStmt, ast: &Ast, assigned: &FxHashSet<String>) {
        // The target is assigned by the loop, not read by its iterable.
        self.check_uses_in_statement_impl(for_stmt.iter, ast, assigned, Some(for_stmt.target));

        let mut loop_assigned = assigned.clone();

        Self::collect_assignment_target(for_stmt.target, ast, &mut loop_assigned);

        for &body_stmt in &for_stmt.body {
            self.check_uses_in_statement_impl(body_stmt, ast, &loop_assigned, None);
        }

        // The loop may not run, so its else clause retains the original assignment set.
        if let Some(else_body) = &for_stmt.else_body {
            for &else_stmt in else_body {
                self.check_uses_in_statement_impl(else_stmt, ast, assigned, None);
            }
        }
    }

    /// Checks for uses of variables in a statement, ensuring they're assigned.
    fn check_uses_in_statement(
        &mut self,
        node_id: NodeId,
        ast: &Ast,
        assigned: &FxHashSet<String>,
    ) {
        self.check_uses_in_statement_impl(node_id, ast, assigned, None);
    }

    /// Internal implementation of `check_uses_in_statement` with `skip_node` support.
    ///
    /// The `skip_node` parameter allows skipping a specific node (used for for-loop targets).
    fn check_uses_in_statement_impl(
        &mut self,
        node_id: NodeId,
        ast: &Ast,
        assigned: &FxHashSet<String>,
        skip_node: Option<NodeId>,
    ) {
        if skip_node == Some(node_id) {
            return;
        }

        let Some(node) = ast.get_node(node_id) else {
            return;
        };

        if node.kind == NodeKind::Expression
            && let Ok(var_expr) = ast.get_as::<VariableExpr>(node_id)
            && let Some(name) = ast.resolve(var_expr.name)
            && !assigned.contains(name)
            && !self.is_module_function(name)
        {
            self.errors.push(SemanticError::UseBeforeAssignment {
                name: name.to_string(),
                span: node.span,
            });
        }

        if node.kind == NodeKind::Statement {
            if let Ok(assign) = ast.get_as::<AssignmentStmt>(node_id) {
                // Only the value is read by an ordinary assignment.
                self.check_uses_in_statement_impl(assign.value, ast, assigned, skip_node);

                return;
            }

            if let Ok(aug_assign) = ast.get_as::<AugmentedAssignmentStmt>(node_id) {
                self.check_uses_in_statement_impl(aug_assign.target, ast, assigned, skip_node);
                self.check_uses_in_statement_impl(aug_assign.value, ast, assigned, skip_node);

                return;
            }

            if let Ok(for_stmt) = ast.get_as::<ForStmt>(node_id) {
                self.check_loop_uses(for_stmt, ast, assigned);

                return;
            }
        }

        for child_id in node.data.children() {
            self.check_uses_in_statement_impl(child_id, ast, assigned, skip_node);
        }
    }

    /// Collects for-loop targets and adds them to the GEN sets of loop condition blocks.
    /// This is called before `compute_gen_set` to ensure loop variables are treated as assigned.
    fn collect_loop_targets(&mut self, ast: &Ast, func_id: NodeId) {
        if let Ok(func) = ast.get_as::<FunctionDecl>(func_id) {
            for stmt_id in &func.body {
                self.collect_loop_targets_from_stmt(*stmt_id, ast);
            }
        }
    }

    /// Recursively collects for-loop targets from a statement tree.
    fn collect_loop_targets_from_stmt(&mut self, stmt_id: NodeId, ast: &Ast) {
        let Ok(for_stmt) = ast.get_as::<ForStmt>(stmt_id) else {
            let Some(node) = ast.get_node(stmt_id) else {
                return;
            };

            for child_id in node.data.children() {
                self.collect_loop_targets_from_stmt(child_id, ast);
            }

            return;
        };

        // Use the first block containing the iterable, as in CFG construction.
        let target_block_id = self
            .cfg
            .blocks()
            .iter()
            .find(|block| block.statements.contains(&for_stmt.iter))
            .map(|block| block.id);

        if let Some(block_id) = target_block_id {
            let mut temp_vars = FxHashSet::default();

            Self::collect_assignment_target(for_stmt.target, ast, &mut temp_vars);
            self.block_gen.entry(block_id).or_default().extend(temp_vars);
        }

        for &body_stmt in &for_stmt.body {
            self.collect_loop_targets_from_stmt(body_stmt, ast);
        }

        if let Some(else_body) = &for_stmt.else_body {
            for &else_stmt in else_body {
                self.collect_loop_targets_from_stmt(else_stmt, ast);
            }
        }
    }

    /// Performs forward dataflow analysis to compute IN/OUT sets.
    fn compute_dataflow(&mut self, blocks: &[&BasicBlock]) {
        // Preserve the initialized entry IN set while iterating to convergence.
        let entry_id = self.cfg.entry_block().id;
        let mut changed = true;

        while changed {
            changed = false;

            for block in blocks {
                changed |= self.update_block_dataflow(block, entry_id);
            }
        }
    }

    /// Computes the GEN set for a block (variables assigned in the block).
    fn compute_gen_set(&mut self, block_id: usize, ast: &Ast) {
        let mut gen_set = self.block_gen.get(&block_id).cloned().unwrap_or_default();

        if let Some(block) = self.cfg.get_block(block_id) {
            for &stmt_id in &block.statements {
                Self::collect_assignments(stmt_id, ast, &mut gen_set);
            }
        }

        drop(self.block_gen.insert(block_id, gen_set));
    }

    /// Gets the collected errors.
    #[must_use]
    pub fn errors(&self) -> &[SemanticError] {
        &self.errors
    }

    /// Initializes the entry block with function parameters and builtins as definitely assigned.
    fn initialize_parameters(&mut self, ast: &Ast, func_id: NodeId) {
        let Ok(func) = ast.get_as::<FunctionDecl>(func_id) else {
            return;
        };
        let mut assigned = FxHashSet::default();

        // Parameters are always assigned when the function is called.
        for param_id in &func.parameters {
            if let Ok(param) = ast.get_as::<ParameterIdent>(*param_id)
                && let Some(name) = ast.resolve(param.name)
            {
                let _ = assigned.insert(name.to_string());
            }
        }

        for builtin in BUILTINS {
            let _ = assigned.insert((*builtin).to_string());
        }

        let entry_block = self.cfg.entry_block();

        drop(self.block_in.insert(entry_block.id, assigned));
    }

    /// Checks if a variable is definitely assigned at a given block.
    #[must_use]
    pub fn is_definitely_assigned(&self, var_name: &str, block_id: usize) -> bool {
        self.block_in.get(&block_id).is_some_and(|vars| vars.contains(var_name))
    }

    /// Hoisted functions are available on entry unless a local declaration or write shadows them.
    fn is_module_function(&self, name: &str) -> bool {
        let Some((local, module)) = self.scopes else {
            return false;
        };

        module.get_symbol(name).is_some_and(|symbol| symbol.kind == SymbolKind::Function)
            && local.get_symbol(name).is_none()
            && !self.block_gen.values().any(|writes| writes.contains(name))
    }

    /// Updates one block in the in-place forward dataflow iteration.
    fn update_block_dataflow(&mut self, block: &BasicBlock, entry_id: usize) -> bool {
        let mut changed = false;

        // For entry block, preserve the initialized IN set (parameters)
        // For other blocks, compute IN[B] = ∩ OUT[P] for all predecessors P
        // (intersection means variable is assigned in ALL paths)
        let in_set = self.block_input(block, entry_id);

        // Update IN[B] if changed (only for non-entry blocks)
        if block.id != entry_id {
            let old_in = self.block_in.get(&block.id).cloned().unwrap_or_default();

            if in_set != old_in {
                drop(self.block_in.insert(block.id, in_set.clone()));

                changed = true;
            }
        }

        // Compute OUT[B] = IN[B] ∪ GEN[B]
        let gen_set = self.block_gen.get(&block.id).cloned().unwrap_or_default();
        let mut out_set = in_set;

        out_set.extend(gen_set);

        // Update OUT[B] if changed
        let old_out = self.block_out.get(&block.id).cloned().unwrap_or_default();

        if out_set != old_out {
            drop(self.block_out.insert(block.id, out_set));

            changed = true;
        }

        changed
    }

    /// Validates that all variable uses have prior assignments.
    fn validate_uses(&mut self, ast: &Ast, blocks: &[&BasicBlock]) {
        for block in blocks {
            let mut assigned = self.block_in.get(&block.id).cloned().unwrap_or_default();

            for &stmt_id in &block.statements {
                // Check uses before processing assignments in this statement
                self.check_uses_in_statement(stmt_id, ast, &assigned);

                // Now collect assignments from this statement for subsequent statements
                Self::collect_assignments(stmt_id, ast, &mut assigned);
            }
        }
    }

    /// Collects variable names from an assignment target.
    fn collect_assignment_target(
        target_id: NodeId,
        ast: &Ast,
        assignments: &mut FxHashSet<String>,
    ) {
        let Some(node) = ast.get_node(target_id) else {
            return;
        };

        match node.kind {
            NodeKind::Identifier | NodeKind::Expression => {
                // Try to get as VariableExpr
                if let Ok(var_expr) = ast.get_as::<VariableExpr>(target_id)
                    && let Some(name) = ast.resolve(var_expr.name)
                {
                    let _ = assignments.insert(name.to_string());
                }

                // Also check children (e.g., tuple unpacking)
                for child_id in node.data.children() {
                    Self::collect_assignment_target(child_id, ast, assignments);
                }
            }
            _ => {
                // Check children for nested targets
                for child_id in node.data.children() {
                    Self::collect_assignment_target(child_id, ast, assignments);
                }
            }
        }
    }

    /// Recursively collects all assignments in a statement and its children.
    fn collect_assignments(node_id: NodeId, ast: &Ast, assignments: &mut FxHashSet<String>) {
        let Some(node) = ast.get_node(node_id) else {
            return;
        };

        match node.kind {
            NodeKind::Declaration => {
                // Check if it's a VariableDecl (annotated assignment like `x: int = 5`)
                if let Ok(var_decl) = ast.get_as::<VariableDecl>(node_id)
                    && var_decl.value.is_some()
                    && let Some(name) = ast.resolve(var_decl.name)
                {
                    let _ = assignments.insert(name.to_string());
                }

                // Visit children for nested declarations
                for child_id in node.data.children() {
                    Self::collect_assignments(child_id, ast, assignments);
                }
            }
            NodeKind::Statement => {
                // Try specific statement types that assign variables
                if let Ok(assign) = ast.get_as::<AssignmentStmt>(node_id) {
                    Self::collect_assignment_target(assign.target, ast, assignments);
                } else if let Ok(aug_assign) = ast.get_as::<AugmentedAssignmentStmt>(node_id) {
                    Self::collect_assignment_target(aug_assign.target, ast, assignments);
                } else if let Ok(for_stmt) = ast.get_as::<ForStmt>(node_id) {
                    // For loop target is assigned
                    Self::collect_assignment_target(for_stmt.target, ast, assignments);
                } else if ast.get_as::<IfStmt>(node_id).is_ok()
                    || ast.get_as::<WhileStmt>(node_id).is_ok()
                    || ast.get_as::<ForStmt>(node_id).is_ok()
                {
                    // Control flow statements: DON'T recursively visit children
                    // Their bodies are in separate blocks, so assignments there
                    // should NOT be in this block's GEN set
                    return;
                }

                // Visit children for nested statements (but not for control flow)
                for child_id in node.data.children() {
                    Self::collect_assignments(child_id, ast, assignments);
                }
            }
            NodeKind::Expression => {
                // Assignment expressions also assign variables
                if let Ok(assign_expr) = ast.get_as::<AssignmentExpr>(node_id) {
                    Self::collect_assignment_target(assign_expr.target, ast, assignments);
                }

                // Visit children
                for child_id in node.data.children() {
                    Self::collect_assignments(child_id, ast, assignments);
                }
            }
            _ => {
                // Visit children
                for child_id in node.data.children() {
                    Self::collect_assignments(child_id, ast, assignments);
                }
            }
        }
    }
}
