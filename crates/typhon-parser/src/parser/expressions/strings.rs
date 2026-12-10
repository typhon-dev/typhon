//! String expression parsing.

use std::sync::Arc;

use typhon_ast::nodes::{
    AnyNode,
    FmtStringExpr,
    FmtStringPart,
    NodeID,
    NodeKind,
    TemplateStringExpr,
    TemplateStringPart,
};
use typhon_lexer::TokenKind;
use typhon_source::types::Span;

use crate::diagnostics::{ParseErrorBuilder, ParseResult};
use crate::parser::{Parse, Parser};

impl Parser<'_> {
    /// Parse an expression embedded in an f-string or template string
    fn parse_embedded_expression(&self, expr_str: &str) -> ParseResult<NodeID> {
        let mut expr_parser = Parser::new(expr_str, self.file_id, Arc::clone(&self.source_manager));
        expr_parser.parse_expression()
    }
}

impl Parse for FmtStringExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start = parser.current_token().span().start;
        let end = parser.current_token().span().end;
        let is_multiline = match parser.current_token().kind() {
            TokenKind::FmtStringLiteral => false,
            TokenKind::MultilineFmtStringLiteral => true,
            _ => {
                return Err(ParseErrorBuilder::new()
                    .message("Expected f-string")
                    .span(parser.create_source_span(start, end))
                    .build());
            }
        };
        let is_raw = parser.current.lexeme.starts_with("rf")
            || parser.current.lexeme.starts_with("fr")
            || parser.current.lexeme.starts_with("RF")
            || parser.current.lexeme.starts_with("FR");
        let lexeme = if is_multiline {
            &parser.current.lexeme[if is_raw { 3 } else { 2 }..parser.current.lexeme.len() - 3]
        } else {
            &parser.current.lexeme[if is_raw { 3 } else { 2 }..parser.current.lexeme.len() - 1]
        };

        parser.skip();

        let mut parts = vec![];
        let mut literal_start = 0;
        let mut brace_depth = 0;
        let mut expr_start = 0;
        let mut expr_end = 0;
        let chars: Vec<(usize, char)> = lexeme.char_indices().collect();
        let mut i = 0;

        while i < chars.len() {
            let (idx, c) = chars[i];

            match c {
                '{' => {
                    if i + 1 < chars.len() && chars[i + 1].1 == '{' {
                        i += 2;

                        continue;
                    }

                    if brace_depth == 0 {
                        if idx > literal_start {
                            let literal = &lexeme[literal_start..idx];

                            parts.push(FmtStringPart::Literal(literal.to_string()));
                        }

                        expr_start = idx + 1;
                        expr_end = idx + 1;
                    }

                    brace_depth += 1;
                }
                '}' => {
                    if i + 1 < chars.len() && chars[i + 1].1 == '}' {
                        i += 2;

                        continue;
                    }

                    if brace_depth > 0 {
                        brace_depth -= 1;

                        if brace_depth == 0 {
                            let expr_str = &lexeme[expr_start..expr_end];
                            let expr_node = parser.parse_embedded_expression(expr_str)?;

                            parts.push(FmtStringPart::Expression(expr_node));
                            literal_start = idx + 1;
                        }
                    }
                }
                '!' if brace_depth == 1 => {
                    expr_end = idx;
                }
                ':' if brace_depth == 1 => {
                    if expr_end == expr_start {
                        expr_end = idx;
                    }
                }
                _ => {
                    if brace_depth > 0 && expr_end == idx {
                        expr_end = idx + 1;
                    }
                }
            }

            i += 1;
        }

        if literal_start < lexeme.len() {
            let literal = &lexeme[literal_start..];

            if !literal.is_empty() {
                parts.push(FmtStringPart::Literal(literal.to_string()));
            }
        }

        let span = Span::new(start, parser.current_token().span().start);
        let fmt_string = Self::new(parts, is_raw);
        let node_id =
            parser.alloc_node(NodeKind::Expression, AnyNode::FmtStringExpr(fmt_string), span);

        Ok(node_id)
    }
}

impl Parse for TemplateStringExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeID> {
        let start = parser.current_token().span().start;
        let end = parser.current_token().span().end;
        let is_multiline = match parser.current_token().kind() {
            TokenKind::TmplStringLiteral => false,
            TokenKind::MultilineTmplStringLiteral => true,
            _ => {
                return Err(ParseErrorBuilder::new()
                    .message("Expected template string")
                    .span(parser.create_source_span(start, end))
                    .build());
            }
        };

        let is_raw =
            parser.current.lexeme.starts_with('r') || parser.current.lexeme.starts_with('R');
        let lexeme = if is_multiline {
            &parser.current.lexeme[if is_raw { 2 } else { 1 }..parser.current.lexeme.len() - 3]
        } else {
            &parser.current.lexeme[if is_raw { 2 } else { 1 }..parser.current.lexeme.len() - 1]
        };

        parser.skip();

        let mut parts = vec![];
        let mut start_idx = 0;
        let mut in_expr = false;
        let mut expr_start = 0;

        for (i, c) in lexeme.char_indices() {
            if c == '{' && !in_expr {
                if i > start_idx {
                    let literal = &lexeme[start_idx..i];
                    parts.push(TemplateStringPart::Literal(literal.to_string()));
                }

                in_expr = true;
                expr_start = i + 1;
            } else if c == '}' && in_expr {
                let expr_str = &lexeme[expr_start..i];
                let expr_node = parser.parse_embedded_expression(expr_str)?;

                parts.push(TemplateStringPart::Expression(expr_node));
                in_expr = false;
                start_idx = i + 1;
            }
        }

        if start_idx < lexeme.len() && !in_expr {
            let literal = &lexeme[start_idx..];

            parts.push(TemplateStringPart::Literal(literal.to_string()));
        }

        let span = Span::new(start, parser.current_token().span().start);
        let template_string = Self::new(parts);
        let node_id = parser.alloc_node(
            NodeKind::Expression,
            AnyNode::TemplateStringExpr(template_string),
            span,
        );

        Ok(node_id)
    }
}
