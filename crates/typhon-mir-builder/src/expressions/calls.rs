//! Call expression lowering.

use typhon_ast::expressions::CallExpr;
use typhon_ast::node::{AnyNode, NodeID};
use typhon_mir::instr::{MIRInstr, ValueID};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<CallExpr> for LoweringContext<'_, '_> {
    type Output = ValueID;

    fn lower(&mut self, node_id: NodeID, call: &CallExpr) -> LoweringResult<ValueID> {
        let func_name = if let Some(func_node) = self.ast().get_node(call.func)
            && let AnyNode::VariableExpr(variable) = &func_node.data
        {
            self.ast().resolve(variable.name).map(str::to_string)
        } else {
            None
        };

        let callee = self.lower_expr(call.func)?;
        let mut args = Vec::with_capacity(call.args.len());

        for arg_id in &call.args {
            args.push(self.lower_expr(*arg_id)?);
        }

        if !call.keywords.is_empty() {
            return Err(LoweringError::UnsupportedNode {
                node_kind: "Keyword arguments (requires dict unpacking)".to_string(),
                span: self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span),
            });
        }

        let ty = self.query_expr_type_or_default(node_id);
        let call_result = self.emit(MIRInstr::Call { callee, args, ty });

        if let Some(name) = func_name {
            self.module_mut().set_value_name(call_result, name);
        }

        Ok(call_result)
    }
}
