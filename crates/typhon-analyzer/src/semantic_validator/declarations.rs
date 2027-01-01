//! Declaration semantic validation.

use typhon_ast::declarations::FunctionDecl;
use typhon_ast::expressions::LiteralValue;
use typhon_ast::node::{AnyNode, NodeId};
use typhon_ast::visitor::{VisitNode, VisitorResult};
use typhon_source::types::Span;

use super::SemanticValidator;
use crate::analysis::{ControlFlowGraph, DeadCodeDetector, DefiniteAssignmentAnalyzer};
use crate::error::SemanticError;

impl VisitNode<FunctionDecl> for SemanticValidator<'_> {
    fn visit_node(&mut self, node_id: NodeId, function: &FunctionDecl) -> VisitorResult<()> {
        let first_error = self.errors.len();

        self.context.enter_function();

        for &stmt_id in &function.body {
            let _ = self.visit(stmt_id);
        }

        self.context.exit_function();

        // Build CFG for the function
        let mut cfg = ControlFlowGraph::build_from_function(self.ast, node_id);

        // Parsed `None` is a literal; direct ASTs can also name it with a basic identifier.
        let requires_return = function.return_type.is_some_and(|id| {
            match self.ast.get_node(id).map(|node| &node.data) {
                Some(AnyNode::BasicIdent(ident)) => self.ast.resolve(ident.name) != Some("None"),
                Some(AnyNode::LiteralExpr(literal)) => !matches!(literal.kind, LiteralValue::None),
                _ => true,
            }
        });

        // An invalid jump leaves the CFG without a target. Report the jump at its source
        // rather than interpreting that dead end as a missing return.
        let invalid_jump = self.errors[first_error..].iter().any(|error| {
            matches!(
                error,
                SemanticError::BreakOutsideLoop { .. } | SemanticError::ContinueOutsideLoop { .. }
            )
        });
        let missing_return = if !requires_return {
            false
        } else if invalid_jump {
            cfg.has_reachable_fallthrough()
        } else {
            !cfg.all_paths_reach_exit()
        };

        if missing_return {
            let function_name = self.ast.resolve(function.name).unwrap_or("<unknown>").to_string();
            let span = self.ast.get_node(node_id).map_or_else(Span::default, |node| node.span);

            self.errors.push(SemanticError::MissingReturn { function_name, span });
        }

        // Run definite assignment analysis on the CFG
        let mut def_assign =
            DefiniteAssignmentAnalyzer::new_with_symbols(&cfg, self.symbol_table, node_id);

        if let Err(errors) = def_assign.analyze(self.ast, node_id) {
            self.errors.extend(errors);
        }

        // Run dead code detection
        let mut detector = DeadCodeDetector::new(&mut cfg, self.symbol_table);

        detector.analyze(self.ast);
        self.warnings.extend_from_slice(detector.warnings());

        Ok(())
    }
}
