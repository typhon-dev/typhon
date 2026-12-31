//! Generic type parsing.

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::types::GenericType;
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// Parse a generic type (with type parameters).
    pub(super) fn parse_generic_type(&mut self, base_id: NodeId) -> ParseResult<NodeId> {
        self.skip();

        let base_span = self.get_node_span(base_id)?;
        let mut arg_ids = vec![];

        if !self.check(TokenKind::RightBracket) {
            let arg_id = self.parse_type_expression()?;

            arg_ids.push(arg_id);

            while self.check(TokenKind::Comma) {
                self.skip();

                let arg_id = self.parse_type_expression()?;

                arg_ids.push(arg_id);
            }
        }

        if !self.check(TokenKind::RightBracket) {
            return Err(self.error("Expected ']' to close generic type argument list"));
        }

        self.skip();

        let end_span = Self::token_to_span(&self.current);
        let span = Span::new(base_span.start, end_span.end);
        let generic_type = GenericType::new(base_id, arg_ids.clone());
        let node_id = self.ast.alloc_node(NodeKind::Type, AnyNode::GenericType(generic_type), span);

        self.set_parent(base_id, node_id);

        for arg_id in &arg_ids {
            self.set_parent(*arg_id, node_id);
        }

        Ok(node_id)
    }
}
