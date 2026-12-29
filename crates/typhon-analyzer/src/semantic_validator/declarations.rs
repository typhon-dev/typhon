//! Declaration semantic validation.

use typhon_ast::declarations::FunctionDecl;
use typhon_ast::node::NodeID;
use typhon_ast::visitor::{VisitNode, VisitorResult};
use typhon_source::types::Span;

use super::SemanticValidator;
use crate::analysis::{ControlFlowGraph, DeadCodeDetector, DefiniteAssignmentAnalyzer};
use crate::error::SemanticError;

impl VisitNode<FunctionDecl> for SemanticValidator<'_> {
    fn visit_node(&mut self, node_id: NodeID, function: &FunctionDecl) -> VisitorResult<()> {
        // Build CFG for the function
        let mut cfg = ControlFlowGraph::build_from_function(self.ast, node_id);

        // Check if function has a non-None return type
        let has_return_type = function.return_type.is_some();

        if has_return_type {
            // Check if all paths return
            let all_paths = cfg.all_paths_reach_exit();

            if !all_paths {
                let function_name =
                    self.ast.resolve(function.name).unwrap_or("<unknown>").to_string();
                let span = self.ast.get_node(node_id).map_or_else(Span::default, |node| node.span);

                self.errors.push(SemanticError::MissingReturn { function_name, span });
            }
        }

        // Run definite assignment analysis on the CFG
        let mut def_assign = DefiniteAssignmentAnalyzer::new(&cfg);

        if let Err(errors) = def_assign.analyze(self.ast, node_id) {
            self.errors.extend(errors);
        }

        // Run dead code detection
        let mut detector = DeadCodeDetector::new(&mut cfg, self.symbol_table);

        if detector.analyze(self.ast) == Ok(()) {
            self.warnings.extend(detector.warnings().to_vec());
        }

        self.context.enter_function();

        // Visit function body
        for stmt_id in &function.body {
            let _ = self.visit(*stmt_id);
        }

        self.context.exit_function();

        Ok(())
    }
}
