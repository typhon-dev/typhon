//! Lower a module in source order without discarding executable statements.

use typhon_ast::modules::Module;
use typhon_ast::node::{AnyNode, NodeId};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<Module> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, module: &Module) -> LoweringResult<()> {
        for &statement_id in &module.statements {
            let statement =
                self.ast().get_node(statement_id).ok_or_else(|| LoweringError::InternalError {
                    message: format!("Module statement not found: {statement_id}"),
                    span: self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span),
                })?;

            if !matches!(statement.data, AnyNode::FunctionDecl(_)) {
                return Err(LoweringError::UnsupportedNode {
                    node_kind: format!("{:?}", statement.kind),
                    span: statement.span,
                });
            }

            self.lower_function(statement_id)?;
        }

        Ok(())
    }
}
