//! Function-local declarations reserve storage even when initialization is deferred.

use typhon_ast::declarations::VariableDecl;
use typhon_ast::node::NodeId;
use typhon_mir::instr::MirOp;
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl Lower<VariableDecl> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, declaration: &VariableDecl) -> LoweringResult<()> {
        let name = self
            .ast()
            .resolve(declaration.name)
            .ok_or_else(|| LoweringError::InternalError {
                message: format!("Variable name not found: {}", declaration.name),
                span: self.ast().get_node(node_id).map_or_else(Span::default, |node| node.span),
            })?
            .to_owned();
        let ty = self.get_type(node_id);
        let local =
            self.current_function()?.allocate_local(Some(name.clone()), ty, !declaration.is_final);

        self.register_local(name, local);

        if let Some(initializer) = declaration.value {
            let value = self.lower_expr(initializer)?;

            self.emit_effect(MirOp::Store { local, value });
        }

        Ok(())
    }
}
