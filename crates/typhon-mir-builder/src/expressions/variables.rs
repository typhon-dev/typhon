//! Variable expression lowering.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::node::NodeID;
use typhon_mir::instr::{MIRInstr, ValueID};
use typhon_mir::types::MIRType;
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;
use crate::symbol_resolution::NameClassification;

impl Lower<VariableExpr> for LoweringContext<'_, '_> {
    type Output = ValueID;

    fn lower(&mut self, node_id: NodeID, variable: &VariableExpr) -> LoweringResult<ValueID> {
        let span = self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span);

        let name =
            self.ast().resolve(variable.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Variable name not found: {}", variable.name),
                span,
            })?;

        let ty = self.query_name_type(name).unwrap_or(MIRType::Object { type_id: None });

        if let Some(classification) = self.classify_name(name) {
            match classification {
                NameClassification::Local => {
                    let local_id = self.get_local(name)?;

                    Ok(self.emit(MIRInstr::Load { local: local_id, ty }))
                }
                NameClassification::Captured => {
                    if let Ok(local_id) = self.get_local(name) {
                        Ok(self.emit(MIRInstr::Load { local: local_id, ty }))
                    } else {
                        Ok(self.emit(MIRInstr::LoadGlobal { name: name.to_string(), ty }))
                    }
                }
                NameClassification::Global | NameClassification::Builtin => {
                    Ok(self.emit(MIRInstr::LoadGlobal { name: name.to_string(), ty }))
                }
            }
        } else if let Ok(local_id) = self.get_local(name) {
            Ok(self.emit(MIRInstr::Load { local: local_id, ty }))
        } else {
            Ok(self.emit(MIRInstr::LoadGlobal { name: name.to_string(), ty }))
        }
    }
}
