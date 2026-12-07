//! Mapping pattern parsing.

use typhon_ast::nodes::{AnyNode, MappingPattern, MappingPatternItem, NodeID, NodeKind};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for MappingPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;

        parser.expect(TokenKind::LeftBrace)?;

        let mut items = Vec::new();
        let mut starred = None;

        if !parser.check(TokenKind::RightBrace) {
            loop {
                if parser.check(TokenKind::DoubleStar) {
                    if starred.is_some() {
                        let span = parser.create_source_span(
                            parser.current_token().span.start,
                            parser.current_token().span.end,
                        );

                        return Err(ParseError::invalid_syntax(
                            "Only one double-starred expression allowed in a mapping pattern",
                            span,
                        ));
                    }

                    parser.skip();
                    starred = Some(parser.parse_pattern()?);
                } else {
                    let key = parser.parse_expression()?;

                    parser.expect(TokenKind::Colon)?;

                    let value = parser.parse_pattern()?;

                    items.push(MappingPatternItem::new(key, value));
                }

                if parser.check(TokenKind::Comma) {
                    parser.skip();

                    if parser.check(TokenKind::RightBrace) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        parser.expect(TokenKind::RightBrace)?;

        let end_pos = parser.current_token().span().end;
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
