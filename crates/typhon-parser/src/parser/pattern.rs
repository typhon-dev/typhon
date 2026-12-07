//! Pattern parsing for the Typhon programming language.

use typhon_ast::nodes::{
    AnyNode,
    AsPattern,
    ClassPattern,
    ClassPatternKeyword,
    IdentifierPattern,
    LiteralPattern,
    MappingPattern,
    MappingPatternItem,
    MatchCase,
    MatchStmt,
    NodeID,
    NodeKind,
    SequencePattern,
    VariableExpr,
    WildcardPattern,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use super::{Parse, Parser};
use crate::diagnostics::{ParseError, ParseResult};

impl Parse for MatchCase {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;

        parser.skip();
        let pattern = parser.parse_pattern()?;

        let guard = if parser.check(TokenKind::If) {
            parser.skip();
            Some(parser.parse_expression()?)
        } else {
            None
        };

        let body = parser.parse_block()?;

        let end_pos = if body.is_empty() {
            parser.current_token().span.start
        } else {
            let last_stmt = body.last().unwrap();
            parser.get_node_span(*last_stmt)?.end
        };

        let span = Span::new(start_pos, end_pos);
        let case_stmt = Self::new(pattern, guard, body.clone(), NodeID::placeholder(), span);
        let node_id = parser.ast.alloc_node(NodeKind::Pattern, AnyNode::MatchCase(case_stmt), span);

        parser.set_parent(pattern, node_id);

        if let Some(guard_expr) = guard {
            parser.set_parent(guard_expr, node_id);
        }

        for stmt in &body {
            parser.set_parent(*stmt, node_id);
        }

        Ok(node_id)
    }
}

impl Parse for LiteralPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let value = parser.parse_expression()?;
        let end_pos = parser.get_node_span(value)?.end;
        let span = Span::new(start_pos, end_pos);
        let literal_pattern = Self::new(value, NodeID::placeholder(), span);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::LiteralPattern(literal_pattern),
            span,
        );

        parser.set_parent(value, node_id);

        Ok(node_id)
    }
}

impl Parse for IdentifierPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        let name = parser.parse_identifier()?;
        let end_pos = parser.get_node_span(name)?.end;
        let span = Span::new(start_pos, end_pos);
        let identifier_pattern = Self::new(name, NodeID::placeholder(), span);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::IdentifierPattern(identifier_pattern),
            span,
        );

        parser.set_parent(name, node_id);

        Ok(node_id)
    }
}

impl Parse for WildcardPattern {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let token = parser.current_token().clone();
        let span = parser.token_to_span(&token);
        parser.skip();
        let wildcard_pattern = Self::new(NodeID::placeholder(), span);
        let node_id = parser.ast.alloc_node(
            NodeKind::Pattern,
            AnyNode::WildcardPattern(wildcard_pattern),
            span,
        );

        Ok(node_id)
    }
}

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

        let mut patterns = Vec::new();
        let mut starred = None;

        if !parser.check(close) {
            loop {
                if parser.check(TokenKind::Star) {
                    if starred.is_some() {
                        let span = parser.create_source_span(
                            parser.current_token().span.start,
                            parser.current_token().span.end,
                        );

                        return Err(ParseError::invalid_syntax(
                            "Only one starred expression allowed in a sequence pattern",
                            span,
                        ));
                    }

                    parser.skip();
                    starred = Some(parser.parse_pattern()?);
                } else {
                    patterns.push(parser.parse_pattern()?);
                }

                if parser.check(TokenKind::Comma) {
                    parser.skip();

                    if parser.check(close) {
                        break;
                    }
                } else {
                    break;
                }
            }
        }

        parser.expect(close)?;

        let end_pos = parser.current_token().span().end;
        let span = Span::new(start_pos, end_pos);
        let sequence_pattern = Self::new(patterns.clone(), starred, NodeID::placeholder(), span);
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
        let mapping_pattern = Self::new(items.clone(), starred, NodeID::placeholder(), span);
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
                    let name_str = name_token.lexeme.to_string();
                    let variable = VariableExpr::new(name_str, NodeID::placeholder(), name_span);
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
        let class_pattern =
            Self::new(class_name, patterns.clone(), keywords.clone(), NodeID::placeholder(), span);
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

impl Parse for MatchStmt {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start_pos = parser.current_token().span.start;
        parser.skip();
        let subject = parser.parse_expression()?;
        parser.expect(TokenKind::Colon)?;

        let mut cases = Vec::new();
        parser.expect(TokenKind::Newline)?;
        parser.expect(TokenKind::Indent)?;

        let indent_level = parser.context_stack.current_indent_level() + 1;
        parser.context_stack.current_mut().indent_level = indent_level;

        while !parser.check(TokenKind::Dedent) && !parser.check(TokenKind::EndOfFile) {
            if parser.check(TokenKind::Case) {
                let case = parser.parse::<MatchCase>()?;
                cases.push(case);
            } else {
                let token = parser.current_token();
                let span = parser.create_source_span(token.span.start, token.span.end);
                return Err(ParseError::unexpected_token(token.kind, vec![TokenKind::Case], span));
            }

            parser.skip_newlines();
        }

        parser.expect(TokenKind::Dedent)?;

        let end_pos = if cases.is_empty() {
            parser.current_token().span.start
        } else {
            let last_case = cases.last().unwrap();
            parser.get_node_span(*last_case)?.end
        };

        let span = Span::new(start_pos, end_pos);
        let match_stmt = Self::new(subject, cases.clone(), NodeID::placeholder(), span);
        let node_id =
            parser.ast.alloc_node(NodeKind::Statement, AnyNode::MatchStmt(match_stmt), span);

        parser.set_parent(subject, node_id);
        for case in &cases {
            parser.set_parent(*case, node_id);
        }

        Ok(node_id)
    }
}

impl Parser<'_> {
    fn parse_pattern(&mut self) -> ParseResult<NodeID> {
        let pattern = self.parse_primary_pattern()?;

        if self.check(TokenKind::As) {
            let start_pos = self.get_node_span(pattern)?.start;

            self.skip();

            let name = self.parse_identifier()?;
            let end_pos = self.get_node_span(name)?.end;
            let span = Span::new(start_pos, end_pos);
            let as_pattern = AsPattern::new(pattern, name, NodeID::placeholder(), span);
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
