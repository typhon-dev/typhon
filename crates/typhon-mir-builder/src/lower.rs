//! Typed AST-to-MIR lowering traits.

use typhon_ast::nodes::{ASTNode, NodeID};
use typhon_source::types::Span;

use crate::context::LoweringContext;
use crate::error::{LoweringError, LoweringResult};

/// Lowers one concrete AST node type into MIR.
pub trait Lower<N>
where N: ASTNode {
    /// The value produced by lowering `N`.
    type Output;

    /// Lowers `node` with its arena identifier.
    ///
    /// ## Errors
    ///
    /// Returns a lowering error when the node-specific lowering fails.
    fn lower(&mut self, node_id: NodeID, node: &N) -> LoweringResult<Self::Output>;
}

impl LoweringContext<'_, '_> {
    /// Lowers a node as a concrete AST node type.
    ///
    /// ## Errors
    ///
    /// Returns a lowering error if the node does not exist, has the wrong type,
    /// or node-specific lowering fails.
    pub fn lower_as<N>(&mut self, node_id: NodeID) -> LoweringResult<<Self as Lower<N>>::Output>
    where
        Self: Lower<N>,
        N: ASTNode + Clone + 'static, {
        let ast_node =
            self.ast().get_node(node_id).ok_or_else(|| LoweringError::InternalError {
                message: format!("Node not found: {node_id}"),
                span: Span::default(),
            })?;

        let node = ast_node
            .data
            .get_as::<N>()
            .map_err(|message| LoweringError::InternalError { message, span: ast_node.span })?
            .clone();

        <Self as Lower<N>>::lower(self, node_id, &node)
    }
}
