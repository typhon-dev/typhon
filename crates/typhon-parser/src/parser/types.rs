//! Type annotation parsing for the Typhon programming language.
//!
//! This module handles parsing different types of type annotations,
//! including callable, generic, literal, tuple, and union type.

use typhon_ast::nodes::{
    AnyNode,
    CallableType,
    GenericType,
    LiteralType,
    NodeID,
    NodeKind,
    TupleType,
    UnionType,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use super::{Parse, Parser};
use crate::diagnostics::ParseResult;

impl Parse for CallableType {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_span = parser.token_to_span(&parser.current);

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' after 'Callable'"));
        }

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' for parameter list in Callable type"));
        }

        parser.skip();

        let mut param_ids = Vec::new();

        if !parser.check(TokenKind::RightBracket) {
            let param_id = parser.parse_type_expression()?;
            param_ids.push(param_id);

            while parser.check(TokenKind::Comma) {
                parser.skip();
                let param_id = parser.parse_type_expression()?;
                param_ids.push(param_id);
            }
        }

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close parameter list in Callable type"));
        }

        parser.skip();

        if !parser.check(TokenKind::Comma) {
            return Err(parser.error("Expected ',' after parameter list in Callable type"));
        }

        parser.skip();

        let return_type_id = parser.parse_type_expression()?;

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close Callable type"));
        }

        parser.skip();

        let end_span = parser.token_to_span(&parser.current);
        let span = Span::new(start_span.start, end_span.end);
        let function_type = Self {
            param_ids: param_ids.clone(),
            return_type_id,
            id: NodeID::placeholder(),
            parent: None,
            span,
        };
        let node_id =
            parser.ast.alloc_node(NodeKind::Type, AnyNode::CallableType(function_type), span);

        for param_id in &param_ids {
            parser.set_parent(*param_id, node_id);
        }

        parser.set_parent(return_type_id, node_id);

        Ok(node_id)
    }
}

impl Parse for LiteralType {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_span = parser.token_to_span(&parser.current);

        parser.skip();

        if !parser.check(TokenKind::LeftBracket) {
            return Err(parser.error("Expected '[' after 'Literal'"));
        }

        parser.skip();

        let mut value_ids = Vec::new();

        if !parser.check(TokenKind::RightBracket) {
            let value_id = parser.parse_expression()?;
            value_ids.push(value_id);

            while parser.check(TokenKind::Comma) {
                parser.skip();

                if parser.check(TokenKind::RightBracket) {
                    break;
                }

                let value_id = parser.parse_expression()?;
                value_ids.push(value_id);
            }
        }

        if !parser.check(TokenKind::RightBracket) {
            return Err(parser.error("Expected ']' to close Literal type"));
        }

        parser.skip();

        let end_span = parser.token_to_span(&parser.current);
        let span = Span::new(start_span.start, end_span.end);
        let literal_type = Self::new(value_ids.clone(), NodeID::placeholder(), span);
        let node_id =
            parser.ast.alloc_node(NodeKind::Type, AnyNode::LiteralType(literal_type), span);

        for value_id in &value_ids {
            parser.set_parent(*value_id, node_id);
        }

        Ok(node_id)
    }
}

impl Parser<'_> {
    /// Parse a generic type (with type parameters).
    fn parse_generic_type(&mut self, base_id: NodeID) -> ParseResult<NodeID> {
        self.skip();
        let base_span = self.get_node_span(base_id)?;
        let mut arg_ids = Vec::new();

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
        let end_span = self.token_to_span(&self.current);
        let span = Span::new(base_span.start, end_span.end);
        let generic_type = GenericType {
            base_id,
            arg_ids: arg_ids.clone(),
            id: NodeID::placeholder(),
            parent: None,
            span,
        };
        let node_id = self.ast.alloc_node(NodeKind::Type, AnyNode::GenericType(generic_type), span);

        self.set_parent(base_id, node_id);
        for arg_id in &arg_ids {
            self.set_parent(*arg_id, node_id);
        }

        Ok(node_id)
    }

    /// Parse a tuple type (e.g. `tuple[int, str, float]`).
    fn parse_tuple_type(&mut self, base_id: NodeID) -> ParseResult<NodeID> {
        self.skip();
        let base_span = self.get_node_span(base_id)?;
        let mut element_type_ids = Vec::new();

        if !self.check(TokenKind::RightBracket) {
            let element_id = self.parse_type_expression()?;
            element_type_ids.push(element_id);

            while self.check(TokenKind::Comma) {
                self.skip();

                if self.check(TokenKind::RightBracket) {
                    break;
                }

                let element_id = self.parse_type_expression()?;
                element_type_ids.push(element_id);
            }
        }

        if !self.check(TokenKind::RightBracket) {
            return Err(self.error("Expected ']' to close tuple type"));
        }

        self.skip();
        let end_span = self.token_to_span(&self.current);
        let span = Span::new(base_span.start, end_span.end);
        let tuple_type = TupleType::new(element_type_ids.clone(), NodeID::placeholder(), span);
        let node_id = self.ast.alloc_node(NodeKind::Type, AnyNode::TupleType(tuple_type), span);

        for element_id in &element_type_ids {
            self.set_parent(*element_id, node_id);
        }

        Ok(node_id)
    }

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

    /// Parse a union type (e.g. int | str).
    fn parse_union_type(&mut self, first_type_id: NodeID) -> ParseResult<NodeID> {
        let first_span = self.get_node_span(first_type_id)?;
        let mut type_ids = vec![first_type_id];

        while self.check(TokenKind::Pipe) {
            self.skip();
            let next_type_id = self.parse_type_expression()?;
            type_ids.push(next_type_id);
        }

        let last_type_id = *type_ids.last().expect("type_ids should not be empty");
        let last_type_span = self.get_node_span(last_type_id)?;
        let span = Span::new(first_span.start, last_type_span.end);
        let union_type = UnionType::new(type_ids.clone(), NodeID::placeholder(), span);
        let node_id = self.ast.alloc_node(NodeKind::Type, AnyNode::UnionType(union_type), span);

        for type_id in &type_ids {
            self.set_parent(*type_id, node_id);
        }

        Ok(node_id)
    }
}
