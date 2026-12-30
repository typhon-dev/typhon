//! Core statement lowering.

use typhon_ast::node::NodeId;
use typhon_ast::statements::ExpressionStmt;

use crate::context::LoweringContext;
use crate::error::LoweringResult;
use crate::lower::Lower;

impl Lower<ExpressionStmt> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, _node_id: NodeId, statement: &ExpressionStmt) -> LoweringResult<()> {
        self.lower_expr(statement.expression)?;

        Ok(())
    }
}
