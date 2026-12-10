//! Class pattern parsing.

use typhon_ast::nodes::{
    AnyNode,
    ClassPattern,
    ClassPatternKeyword,
    NodeID,
    NodeKind,
    VariableExpr,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for ClassPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let class_name = parser.parse_identifier()?;

        parser.expect(TokenKind::LeftParen)?;

        let mut patterns = Vec::new();
        let mut keywords = Vec::new();
        let mut seen_keyword = false;

        if !parser.check(TokenKind::RightParen) {
            loop {
                if parser.check(TokenKind::Identifier)
                    && parser.peek_token().kind == TokenKind::Assign
                {
                    seen_keyword = true;
                    let name_token = parser.current_token();
                    let name_span = parser.token_to_span(name_token);
                    let name_str = parser.ast.intern(name_token.lexeme);
                    let variable = VariableExpr::new(name_str);
                    let name_node_id = parser.ast.alloc_node(
                        NodeKind::Expression,
                        AnyNode::VariableExpr(variable),
                        name_span,
                    );

                    parser.skip();
                    parser.skip();

                    let pattern = parser.parse_pattern()?;

                    keywords.push(ClassPatternKeyword::new(name_node_id, pattern));
                } else if !seen_keyword {
                    patterns.push(parser.parse_pattern()?);
                } else {
                    let span = parser.create_source_span(
                        parser.current_token().span.start,
                        parser.current_token().span.end,
                    );

                    return Err(ParseError::invalid_syntax(
                        "Positional patterns must come before keyword patterns",
                        span,
                    ));
                }

                if parser.check(TokenKind::Comma) {
                    parser.skip();

                    if parser.check(TokenKind::RightParen) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        parser.expect(TokenKind::RightParen)?;

        let end_pos = parser.current_token().span().end;
        let span = Span::new(start_pos, end_pos);
        let class_pattern = Self::new(class_name, patterns.clone(), keywords.clone());
        let node_id =
            parser.ast.alloc_node(NodeKind::Pattern, AnyNode::ClassPattern(class_pattern), span);

        parser.set_parent(class_name, node_id);

        for pattern in &patterns {
            parser.set_parent(*pattern, node_id);
        }

        for keyword in &keywords {
            parser.set_parent(keyword.name, node_id);
            parser.set_parent(keyword.pattern, node_id);
        }

        Ok(node_id)
    }
}
