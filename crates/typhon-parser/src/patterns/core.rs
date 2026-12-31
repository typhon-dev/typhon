//! Core pattern parsing for the Typhon programming language.

use typhon_ast::expressions::{LiteralExpr, UnaryOpExpr, UnaryOpKind};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::patterns::{
    AsPattern,
    ClassPattern,
    IdentifierPattern,
    LiteralPattern,
    MappingPattern,
    OrPattern,
    SequencePattern,
    WildcardPattern,
};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for IdentifierPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;

        if parser.check(TokenKind::Underscore) {
            return Err(parser.error("A capture cannot bind the wildcard '_'"));
        }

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
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;
        let value = parser.parse_pattern_literal()?;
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
    fn parse_alternatives(&mut self) -> ParseResult<NodeId> {
        let start = self.current_token().span.start;
        let (first, mut end) = self.parse_primary_pattern()?;

        if !self.check(TokenKind::Pipe) {
            return Ok(first);
        }

        let mut patterns = vec![first];

        while self.check(TokenKind::Pipe) {
            self.skip();

            let (next, next_end) = self.parse_primary_pattern()?;

            patterns.push(next);
            end = next_end;
        }

        let span = Span::new(start, end);
        let node = AnyNode::OrPattern(OrPattern::new(patterns.clone()));
        let id = self.alloc_node(NodeKind::Pattern, node, span);

        for pattern in patterns {
            self.set_parent(pattern, id);
        }

        Ok(id)
    }

    pub(super) fn parse_pattern(&mut self) -> ParseResult<NodeId> {
        let start = self.current_token().span.start;
        let pattern = self.parse_alternatives()?;

        if !self.check(TokenKind::As) {
            return Ok(pattern);
        }

        self.skip();

        if self.check(TokenKind::Underscore) {
            return Err(self.error("A pattern capture cannot bind the wildcard '_'"));
        }

        let name = self.parse_identifier()?;
        let span = Span::new(start, self.get_node_span(name)?.end);
        let capture = AnyNode::AsPattern(AsPattern::new(pattern, name));
        let id = self.alloc_node(NodeKind::Pattern, capture, span);

        self.set_parent(pattern, id);
        self.set_parent(name, id);

        Ok(id)
    }

    /// A literal ends before the next pattern alternative or case guard.
    pub(super) fn parse_pattern_literal(&mut self) -> ParseResult<NodeId> {
        let operator = match self.current_token().kind {
            TokenKind::Minus => UnaryOpKind::Neg,
            TokenKind::Plus => UnaryOpKind::Pos,
            TokenKind::Ellipsis => return Err(self.error("Expected a pattern literal")),
            _ => return self.parse::<LiteralExpr>(),
        };
        let start = self.current_token().span.start;

        self.skip();

        if !self.matches(&[TokenKind::IntLiteral, TokenKind::FloatLiteral]) {
            return Err(self.error("Expected a numeric literal after the sign"));
        }

        let operand = self.parse::<LiteralExpr>()?;
        let span = Span::new(start, self.get_node_span(operand)?.end);
        let unary = AnyNode::UnaryOpExpr(UnaryOpExpr::new(operator, operand));
        let id = self.alloc_node(NodeKind::Expression, unary, span);

        self.set_parent(operand, id);

        Ok(id)
    }

    fn parse_primary_pattern(&mut self) -> ParseResult<(NodeId, usize)> {
        let id = match self.current_token().kind {
            TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::IntLiteral
            | TokenKind::FloatLiteral
            | TokenKind::StringLiteral
            | TokenKind::RawStringLiteral
            | TokenKind::MultilineStringLiteral
            | TokenKind::BytesLiteral
            | TokenKind::MultilineBytesLiteral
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
            TokenKind::LeftBracket => self.parse::<SequencePattern>(),
            TokenKind::LeftParen => return self.parse_sequence_or_group(),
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
        }?;

        Ok((id, self.get_node_span(id)?.end))
    }
}

impl Parse for WildcardPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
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
