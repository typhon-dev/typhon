//! Literal expression parsing.

use typhon_ast::expressions::{LiteralExpr, LiteralValue};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use super::escapes::{LiteralBody, Output};
use crate::diagnostics::{ParseError, ParseErrorBuilder, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for LiteralExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start = parser.current_token().span().start;
        let end = parser.current_token().span().end;
        let span = Span::new(start, end);
        let lexeme = parser.current_token().lexeme();
        let next = parser.peek_token();

        if parser.matches(&[TokenKind::IntLiteral, TokenKind::FloatLiteral])
            && next.kind == TokenKind::Identifier
            && next.span.start == end
        {
            return Err(ParseError::invalid_literal(
                "Invalid or unsupported numeric literal",
                parser.create_source_span(start, next.span.end),
            ));
        }

        let literal_value = match parser.current_token().kind() {
            TokenKind::IntLiteral => {
                if lexeme.starts_with('0') && lexeme.bytes().any(|byte| matches!(byte, b'1'..=b'9'))
                {
                    return Err(ParseError::invalid_literal(
                        "leading zeros are not permitted in nonzero decimal integers",
                        parser.create_source_span(start, end),
                    ));
                }

                if let Ok(v) = lexeme.parse::<i64>() {
                    LiteralValue::Int(v)
                } else {
                    return Err(ParseErrorBuilder::new()
                        .message(format!("Failed to parse integer literal: {lexeme}"))
                        .span(parser.create_source_span(start, end))
                        .build());
                }
            }
            TokenKind::FloatLiteral => {
                if let Ok(v) = lexeme.parse::<f64>() {
                    LiteralValue::Float(v)
                } else {
                    return Err(ParseErrorBuilder::new()
                        .message(format!("Failed to parse float literal: {lexeme}"))
                        .span(parser.create_source_span(start, end))
                        .build());
                }
            }
            TokenKind::StringLiteral
            | TokenKind::RawStringLiteral
            | TokenKind::MultilineStringLiteral
            | TokenKind::BytesLiteral
            | TokenKind::MultilineBytesLiteral => return parser.parse_quoted_literal(),
            TokenKind::True => LiteralValue::Bool(true),
            TokenKind::False => LiteralValue::Bool(false),
            TokenKind::None => LiteralValue::None,
            TokenKind::Ellipsis => LiteralValue::Ellipsis,
            _ => {
                return Err(ParseErrorBuilder::new()
                    .message(format!(
                        "Unexpected token in literal: {:?}",
                        parser.current_token().kind()
                    ))
                    .span(parser.create_source_span(start, end))
                    .build());
            }
        };

        parser.skip();

        let raw_value = parser.ast.intern(lexeme);
        let literal = Self::new(literal_value, raw_value);
        let node_id = parser.alloc_node(NodeKind::Expression, AnyNode::LiteralExpr(literal), span);

        Ok(node_id)
    }
}

impl Parser<'_> {
    /// Keep the original spelling across adjacent tokens, but decode each prefix separately.
    fn parse_quoted_literal(&mut self) -> ParseResult<NodeId> {
        let start = self.current_token().span.start;
        let is_bytes = self.matches(&[TokenKind::BytesLiteral, TokenKind::MultilineBytesLiteral]);
        let mut text = String::new();
        let mut bytes = vec![];
        let mut end;

        loop {
            let token = self.current_token();
            let body = LiteralBody::new(token);
            let output = if is_bytes { Output::Bytes(&mut bytes) } else { Output::Text(&mut text) };

            end = token.span.end;
            body.decode(self, body.text, 0, output)?;
            self.skip();

            let next_bytes = match self.current_token().kind {
                TokenKind::BytesLiteral | TokenKind::MultilineBytesLiteral => true,
                TokenKind::StringLiteral
                | TokenKind::MultilineStringLiteral
                | TokenKind::RawStringLiteral => false,
                _ => break,
            };

            if is_bytes != next_bytes {
                return Err(self.error("Cannot mix bytes and text literals"));
            }
        }

        let value = if is_bytes {
            LiteralValue::Bytes(bytes)
        } else {
            LiteralValue::String(self.ast.intern(text))
        };
        let raw = self.ast.intern(&self.source[start..end]);
        let literal = LiteralExpr::new(value, raw);

        Ok(self.alloc_node(
            NodeKind::Expression,
            AnyNode::LiteralExpr(literal),
            Span::new(start, end),
        ))
    }
}
