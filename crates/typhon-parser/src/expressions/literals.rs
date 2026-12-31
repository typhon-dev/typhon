//! Literal expression parsing.

use typhon_ast::expressions::{LiteralExpr, LiteralValue};
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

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
                let value_str = lexeme
                    .trim_start_matches("0x")
                    .trim_start_matches("0b")
                    .trim_start_matches("0o");

                if let Ok(v) = value_str.parse::<i64>() {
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
            | TokenKind::BytesLiteral => {
                let content = parser.current_token().lexeme_unquote().to_string();
                let content = parser.ast.intern(content);

                LiteralValue::String(content)
            }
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
