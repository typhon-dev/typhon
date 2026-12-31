//! Sequence pattern parsing.

use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::patterns::{IdentifierPattern, SequencePattern, WildcardPattern};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for SequencePattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let (id, _) = parser.parse_sequence_or_group()?;

        if parser.ast.get_as::<Self>(id).is_err() {
            return Err(parser.error("A tuple pattern requires a comma"));
        }

        Ok(id)
    }
}

impl Parser<'_> {
    /// A group reuses its inner node, but its closing delimiter still ends an outer alternative.
    pub(super) fn parse_sequence_or_group(&mut self) -> ParseResult<(NodeId, usize)> {
        let start_pos = self.current_token().span.start;
        let (open, close) = match self.current_token().kind {
            TokenKind::LeftBracket => (TokenKind::LeftBracket, TokenKind::RightBracket),
            TokenKind::LeftParen => (TokenKind::LeftParen, TokenKind::RightParen),
            kind => {
                let span = self.create_source_span(
                    self.current_token().span.start,
                    self.current_token().span.end,
                );

                return Err(ParseError::unexpected_token(
                    kind,
                    vec![TokenKind::LeftBracket, TokenKind::LeftParen],
                    span,
                ));
            }
        };

        self.expect(open)?;

        let mut patterns = vec![];
        let mut starred = None;
        let mut has_comma = false;

        while !self.check(close) {
            if self.check(TokenKind::Star) && starred.is_some() {
                let span = self.create_source_span(
                    self.current_token().span.start,
                    self.current_token().span.end,
                );

                return Err(ParseError::invalid_syntax(
                    "Only one starred expression allowed in a sequence pattern",
                    span,
                ));
            }

            if self.check(TokenKind::Star) {
                self.skip();
                starred = Some(self.parse_star_capture()?);
            } else {
                patterns.push(self.parse_pattern()?);
            }

            if !self.check(TokenKind::Comma) {
                break;
            }

            has_comma = true;
            self.skip();
        }

        let end_pos = self.consume(close)?.span.end;

        if open == TokenKind::LeftParen && !has_comma {
            if let [inner] = patterns.as_slice() {
                return Ok((*inner, end_pos));
            }

            if starred.is_some() {
                return Err(self.error("A starred tuple pattern requires a comma"));
            }
        }

        let span = Span::new(start_pos, end_pos);
        let sequence_pattern = SequencePattern::new(patterns.clone(), starred);
        let node_id = self.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::SequencePattern(sequence_pattern),
            span,
        );

        for pattern in &patterns {
            self.set_parent(*pattern, node_id);
        }

        if let Some(star_pattern) = starred {
            self.set_parent(star_pattern, node_id);
        }

        Ok((node_id, end_pos))
    }

    fn parse_star_capture(&mut self) -> ParseResult<NodeId> {
        if self.check(TokenKind::Underscore) {
            self.parse::<WildcardPattern>()
        } else {
            self.parse::<IdentifierPattern>()
        }
    }
}
