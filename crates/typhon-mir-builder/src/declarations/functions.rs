//! Function declaration lowering.

use typhon_ast::declarations::FunctionDecl;
use typhon_ast::node::{AnyNode, NodeId};
use typhon_mir::builder::FunctionBuilder;
use typhon_mir::instr::{LocalId, MirConst, MirInstr, Terminator};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};
use crate::lower::Lower;

impl LoweringContext<'_, '_> {
    /// Lower a function declaration to MIR.
    ///
    /// ## Errors
    ///
    /// Returns an error if the node is not a function declaration or lowering fails.
    pub fn lower_function(&mut self, func_id: NodeId) -> LoweringResult<()> {
        self.lower_as::<FunctionDecl>(func_id)
    }
}

impl Lower<FunctionDecl> for LoweringContext<'_, '_> {
    type Output = ();

    fn lower(&mut self, node_id: NodeId, function: &FunctionDecl) -> LoweringResult<()> {
        let node = self.ast().get_node(node_id).ok_or_else(|| LoweringError::InternalError {
            message: format!("Function node not found: {node_id}"),
            span: Span::default(),
        })?;
        let params: Vec<(String, MirType)> = function
            .parameters
            .iter()
            .map(|param_id| {
                let param_node =
                    self.ast().get_node(*param_id).ok_or_else(|| LoweringError::InternalError {
                        message: format!("Parameter node not found: {param_id}"),
                        span: node.span,
                    })?;
                let param_name = match &param_node.data {
                    AnyNode::ParameterIdent(param) => self
                        .ast()
                        .resolve(param.name)
                        .ok_or_else(|| LoweringError::InternalError {
                            message: format!("Parameter name not found: {param_id}"),
                            span: param_node.span,
                        })?
                        .to_string(),
                    _ => {
                        return Err(LoweringError::InternalError {
                            message: format!("Parameter is not a ParameterIdent: {param_id}"),
                            span: param_node.span,
                        });
                    }
                };
                let param_ty = self.get_type(*param_id);

                Ok((param_name, param_ty))
            })
            .collect::<LoweringResult<Vec<_>>>()?;
        let return_type = function
            .return_type
            .map_or(MirType::None, |return_annotation| self.get_type(return_annotation));
        let function_name =
            self.ast().resolve(function.name).ok_or_else(|| LoweringError::InternalError {
                message: format!("Function name not found: {node_id}"),
                span: node.span,
            })?;
        let mut builder = FunctionBuilder::new(function_name.to_string(), params, return_type);
        let entry_block = builder.create_block();

        builder.switch_to_block(entry_block);

        for (idx, &param_id) in function.parameters.iter().enumerate() {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "Preserve the existing wrapping 32-bit MIR local-index mapping."
            )]
            let local_id = LocalId(idx as u32);

            if let Some(param_node) = self.ast().get_node(param_id)
                && let AnyNode::ParameterIdent(param_ident) = &param_node.data
                && let Some(name) = self.ast().resolve(param_ident.name)
            {
                self.register_local(name.to_string(), local_id);
            }
        }

        self.set_current_function(Some(builder));

        for stmt_id in &function.body {
            self.lower_stmt(*stmt_id)?;
        }

        if !self.is_current_block_terminated() {
            let builder = self.current_function()?;
            let none_val = builder.add_instruction(MirInstr::Const(MirConst::None));

            builder.set_terminator(Terminator::Return(Some(none_val)));
        }

        let builder = self.take_current_function().ok_or_else(|| LoweringError::InternalError {
            message: "No current function set".to_string(),
            span: node.span,
        })?;
        let mir_func = builder.build();

        self.module_mut().functions.push(mir_func);

        Ok(())
    }
}
