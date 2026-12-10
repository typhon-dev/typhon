//! Type expression parsing.

use typhon_ast::nodes::{CallableType, LiteralType, NodeID};
use typhon_lexer::TokenKind;

use crate::diagnostics::ParseResult;
use crate::parser::Parser;

impl Parser<'_> {
    /// Parse a type expression (any type annotation).
    ///
    /// ## Errors
    ///
    /// Returns a parse error when the current tokens do not form a valid type expression.
    pub fn parse_type_expression(&mut self) -> ParseResult<NodeID> {
        if self.current.kind == TokenKind::Identifier && self.current.lexeme == "Callable" {
            return self.parse::<CallableType>();
        }

        if self.current.kind == TokenKind::Identifier && self.current.lexeme == "Literal" {
            return self.parse::<LiteralType>();
        }

        if self.current.kind == TokenKind::Identifier && self.current.lexeme == "tuple" {
            let id = self.parse_type_identifier()?;

            if self.check(TokenKind::LeftBracket) {
                return self.parse_tuple_type(id);
            }

            return Ok(id);
        }

        let type_id = self.parse_type_identifier()?;

        if self.check(TokenKind::LeftBracket) {
            return self.parse_generic_type(type_id);
        }

        if self.check(TokenKind::Pipe) {
            return self.parse_union_type(type_id);
        }

        Ok(type_id)
    }
}
