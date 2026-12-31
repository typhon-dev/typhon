//! Mapping pattern parsing.

use typhon_ast::expressions::VariableExpr;
use typhon_ast::node::{AnyNode, NodeId, NodeKind};
use typhon_ast::patterns::{IdentifierPattern, MappingPattern, MappingPatternItem};
use typhon_lexer::token::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::ParseResult;
use crate::parser::{Parse, Parser};

impl Parse for MappingPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        let start_pos = parser.current_token().span.start;

        parser.expect(TokenKind::LeftBrace)?;

        let mut items = vec![];
        let mut starred = None;

        while !parser.check(TokenKind::RightBrace) {
            if starred.is_some() {
                return Err(parser.error("A mapping rest capture must be last"));
            }

            if parser.check(TokenKind::DoubleStar) {
                parser.skip();

                starred = Some(parser.parse::<IdentifierPattern>()?);
            } else {
                let key = parser.parse_mapping_key()?;

                parser.expect(TokenKind::Colon)?;

                let value = parser.parse_pattern()?;

                items.push(MappingPatternItem::new(key, value));
            }

            if !parser.check(TokenKind::Comma) {
                break;
            }

            parser.skip();
        }

        let end_pos = parser.consume(TokenKind::RightBrace)?.span.end;
        let span = Span::new(start_pos, end_pos);
        let mapping_pattern = Self::new(items.clone(), starred);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::MappingPattern(mapping_pattern),
            span,
        );

        for item in &items {
            parser.set_parent(item.key, node_id);
            parser.set_parent(item.value, node_id);
        }

        if let Some(star_pattern) = starred {
            parser.set_parent(star_pattern, node_id);
        }

        Ok(node_id)
    }
}

impl Parser<'_> {
    /// Bare names bind in patterns, but keys must be literals or qualified values.
    fn parse_mapping_key(&mut self) -> ParseResult<NodeId> {
        if !self.matches(&[
            TokenKind::Identifier,
            TokenKind::Type,
            TokenKind::Match,
            TokenKind::Case,
        ]) {
            return self.parse_pattern_literal();
        }

        if self.peek_token().kind != TokenKind::Dot {
            return Err(self.error("Expected a literal or dotted name as a mapping pattern key"));
        }

        let mut key = if self.check(TokenKind::Identifier) {
            self.parse::<VariableExpr>()?
        } else {
            self.parse_soft_keyword_as_identifier()?
        };

        while self.check(TokenKind::Dot) {
            key = self.parse_attribute_expr_with_lhs(key)?;
        }

        Ok(key)
    }
}
