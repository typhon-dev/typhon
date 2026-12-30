//! Variable expression lowering.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::node::NodeId;
use typhon_mir::instr::{MirOp, ValueId};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;
use crate::symbol_resolution::NameClassification;

impl Lower<VariableExpr> for LoweringContext<'_, '_> {
    type Output = ValueId;

    fn lower(&mut self, node_id: NodeId, variable: &VariableExpr) -> LoweringResult<ValueId> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);
        let name =
            self.ast().resolve(variable.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Variable name not found: {}", variable.name),
                span,
            })?;
        let ty = self.query_name_type(name).unwrap_or(MirType::Object { type_id: None });

        match self.classify_name(name) {
            Some(NameClassification::Local) => {
                let local_id = self.get_local(name)?;

                Ok(self.emit_value(MirOp::Load { local: local_id, ty }))
            }
            Some(NameClassification::Global | NameClassification::Builtin) => {
                Ok(self.emit_value(MirOp::LoadGlobal { name: name.to_string(), ty }))
            }
            Some(NameClassification::Captured) | None => {
                let instr = match self.get_local(name) {
                    Ok(local) => MirOp::Load { local, ty },
                    Err(_) => MirOp::LoadGlobal { name: name.to_string(), ty },
                };

                Ok(self.emit_value(instr))
            }
        }
    }
}
