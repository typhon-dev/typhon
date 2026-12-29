//! Sequence pattern parsing.

use typhon_ast::node::{AnyNode, NodeID, NodeKind};
use typhon_ast::patterns::SequencePattern;
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};
impl Parse for SequencePattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let (open, close) = match parser.current_token().kind {
            TokenKind::LeftBracket => (TokenKind::LeftBracket, TokenKind::RightBracket),
            TokenKind::LeftParen => (TokenKind::LeftParen, TokenKind::RightParen),
            kind => {
                let span = parser.create_source_span(
                    parser.current_token().span.start,
                    parser.current_token().span.end,
                );

                return Err(ParseError::unexpected_token(
                    kind,
                    vec![TokenKind::LeftBracket, TokenKind::LeftParen],
                    span,
                ));
            }
        };

        parser.expect(open)?;

        let mut patterns = vec![];
        let mut starred = None;

        while !parser.check(close) {
            if parser.check(TokenKind::Star) && starred.is_some() {
                let span = parser.create_source_span(
                    parser.current_token().span.start,
                    parser.current_token().span.end,
                );

                return Err(ParseError::invalid_syntax(
                    "Only one starred expression allowed in a sequence pattern",
                    span,
                ));
            }

            if parser.check(TokenKind::Star) {
                parser.skip();
                starred = Some(parser.parse_pattern()?);
            } else {
                patterns.push(parser.parse_pattern()?);
            }

            if !parser.check(TokenKind::Comma) {
                break;
            }

            parser.skip();
        }

        parser.expect(close)?;

        let end_pos = parser.current_token().span().end;
        let span = Span::new(start_pos, end_pos);
        let sequence_pattern = Self::new(patterns.clone(), starred);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::SequencePattern(sequence_pattern),
            span,
        );

        for pattern in &patterns {
            parser.set_parent(*pattern, node_id);
        }

        if let Some(star_pattern) = starred {
            parser.set_parent(star_pattern, node_id);
        }

        Ok(node_id)
    }
}
