//! Core pattern parsing for the Typhon programming language.

use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_ast::patterns::{
    AsPattern,
    ClassPattern,
    IdentifierPattern,
    LiteralPattern,
    MappingPattern,
    SequencePattern,
    WildcardPattern,
};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};
impl Parse for IdentifierPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let name = parser.parse_identifier()?;
        let end_pos = parser.get_node_span(name)?.end;
        let span = Span::new(start_pos, end_pos);
        let identifier_pattern = Self::new(name);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::IdentifierPattern(identifier_pattern),
            span,
        );

        parser.set_parent(name, node_id);

        Ok(node_id)
    }
}

impl Parse for LiteralPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let value = parser.parse_expression()?;
        let end_pos = parser.get_node_span(value)?.end;
        let span = Span::new(start_pos, end_pos);
        let literal_pattern = Self::new(value);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::LiteralPattern(literal_pattern),
            span,
        );

        parser.set_parent(value, node_id);

        Ok(node_id)
    }
}

impl Parser<'_> {
    pub(super) fn parse_pattern(&mut self) -> ParseResult<NodeID> {
        let pattern = self.parse_primary_pattern()?;

        if self.check(TokenKind::As) {
            let start_pos = self.get_node_span(pattern)?.start;

            self.skip();

            let name = self.parse_identifier()?;
            let end_pos = self.get_node_span(name)?.end;
            let span = Span::new(start_pos, end_pos);
            let as_pattern = AsPattern::new(pattern, name);
            let node_id =
                self.ast.alloc_node(NodeKind::Pattern, AnyNode::AsPattern(as_pattern), span);

            self.set_parent(pattern, node_id);
            self.set_parent(name, node_id);

            Ok(node_id)
        } else {
            Ok(pattern)
        }
    }

    fn parse_primary_pattern(&mut self) -> ParseResult<NodeID> {
        match self.current_token().kind {
            TokenKind::IntLiteral
            | TokenKind::FloatLiteral
            | TokenKind::StringLiteral
            | TokenKind::None
            | TokenKind::True
            | TokenKind::False => self.parse::<LiteralPattern>(),
            TokenKind::Underscore => self.parse::<WildcardPattern>(),
            TokenKind::Identifier => {
                if self.peek_token().kind == TokenKind::LeftParen {
                    self.parse::<ClassPattern>()
                } else {
                    self.parse::<IdentifierPattern>()
                }
            }
            TokenKind::LeftBracket | TokenKind::LeftParen => self.parse::<SequencePattern>(),
            TokenKind::LeftBrace => self.parse::<MappingPattern>(),
            _ => {
                let token = self.current_token();
                let span = self.create_source_span(token.span.start, token.span.end);

                Err(ParseError::unexpected_token(
                    token.kind,
                    vec![
                        TokenKind::IntLiteral,
                        TokenKind::StringLiteral,
                        TokenKind::Identifier,
                        TokenKind::Underscore,
                        TokenKind::LeftBracket,
                        TokenKind::LeftParen,
                        TokenKind::LeftBrace,
                    ],
                    span,
                ))
            }
        }
    }
}

impl Parse for WildcardPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let token = parser.current_token().clone();
        let span = Parser::token_to_span(&token);

        parser.skip();

        let wildcard_pattern = Self::new();
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::WildcardPattern(wildcard_pattern),
            span,
        );

        Ok(node_id)
    }
}
