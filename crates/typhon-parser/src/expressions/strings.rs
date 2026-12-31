//! Interpolated strings and their expression fields.

use std::{collections, mem};

use typhon_ast::expressions::{
    FmtStringExpr,
    FmtStringPart,
    TemplateStringExpr,
    TemplateStringPart,
};
use typhon_ast::node::{AnyNode, AstNode, NodeId, NodeKind};
use typhon_lexer::lexer::Lexer;
use typhon_lexer::token::TokenKind;

use crate::diagnostics::{Diagnostic, ParseError, ParseResult};
use crate::parser::{Parse, Parser};

impl Parse for FmtStringExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        if !parser.matches(&[TokenKind::FmtStringLiteral, TokenKind::MultilineFmtStringLiteral]) {
            return Err(parser.error("Expected f-string"));
        }

        parser.parse_interpolated_string()
    }
}

impl<'src> Parser<'src> {
    /// Start the lexer at the opening brace so whitespace inside the field is not indentation.
    /// Quoted braces are part of their string token, not field delimiters.
    fn parse_field(&mut self, source: &'src str, start: usize) -> ParseResult<(NodeId, usize)> {
        let mut lexer = Lexer::new(source, self.file_id);
        let mut tokens = collections::VecDeque::new();
        let mut depth = 0usize;

        // The caller has already identified the opening brace.
        let _ = lexer.next();

        for mut token in lexer.by_ref() {
            let end = token.span.end;

            token.span.start += start;
            token.span.end += start;

            match token.kind {
                TokenKind::LeftBrace => depth += 1,
                TokenKind::RightBrace if depth == 0 => {
                    let expression = self.parse_field_tokens(tokens, token.span.start)?;

                    return Ok((expression, end));
                }
                TokenKind::RightBrace => depth -= 1,
                _ => {}
            }

            tokens.push_back(token);
        }

        if let Some(error) = lexer.take_errors().into_iter().next() {
            let end = lexer.byte_offset();
            let offset = source[..end].char_indices().next_back().map_or(0, |(index, _)| index);

            return Err(ParseError::lexical_error(
                Diagnostic::from(error).message,
                self.create_source_span(start + offset, start + end),
            ));
        }

        Err(ParseError::invalid_syntax(
            "Unclosed interpolation field",
            self.create_source_span(start, start + 1),
        ))
    }

    fn parse_interpolated_string(&mut self) -> ParseResult<NodeId> {
        let token = self.current_token();
        let span = Self::token_to_span(token);
        let template = matches!(
            token.kind,
            TokenKind::TmplStringLiteral | TokenKind::MultilineTmplStringLiteral
        );
        let quotes = match token.kind {
            TokenKind::MultilineFmtStringLiteral | TokenKind::MultilineTmplStringLiteral => 3,
            _ => 1,
        };
        let prefix = token
            .lexeme
            .find(['\'', '"'])
            .ok_or_else(|| self.error("Expected string delimiter"))?;
        let body_start = prefix + quotes;
        let body = &token.lexeme[body_start..token.lexeme.len() - quotes];
        let mut parts = vec![];
        let mut literal = String::new();
        let mut cursor = 0;

        while let Some(relative) = body[cursor..].find(['{', '}']) {
            let brace = cursor + relative;
            let tail = &body[brace..];

            literal.push_str(&body[cursor..brace]);

            if tail.starts_with("{{") || tail.starts_with("}}") {
                literal.push_str(&tail[..1]);
                cursor = brace + 2;

                continue;
            }

            let start = span.start + body_start + brace;

            if tail.starts_with('}') {
                return Err(ParseError::invalid_syntax(
                    "Unmatched closing brace in interpolated string",
                    self.create_source_span(start, start + 1),
                ));
            }

            if !literal.is_empty() {
                parts.push(FmtStringPart::Literal(mem::take(&mut literal)));
            }

            let (id, consumed) = self.parse_field(tail, start)?;

            parts.push(FmtStringPart::Expression(id));
            cursor = brace + consumed;
        }

        literal.push_str(&body[cursor..]);

        if !literal.is_empty() {
            parts.push(FmtStringPart::Literal(literal));
        }

        let data = if template {
            let parts = parts
                .into_iter()
                .map(|part| match part {
                    FmtStringPart::Literal(text) => TemplateStringPart::Literal(text),
                    FmtStringPart::Expression(id) => TemplateStringPart::Expression(id),
                })
                .collect();

            AnyNode::TemplateStringExpr(TemplateStringExpr::new(parts))
        } else {
            AnyNode::FmtStringExpr(FmtStringExpr::new(parts, prefix == 2))
        };
        let children = data.children();
        let id = self.alloc_node(NodeKind::Expression, data, span);

        for child in children {
            self.set_parent(child, id);
        }

        self.skip();

        Ok(id)
    }
}

impl Parse for TemplateStringExpr {
    fn parse(parser: &mut Parser<'_>) -> ParseResult<NodeId> {
        if !parser.matches(&[TokenKind::TmplStringLiteral, TokenKind::MultilineTmplStringLiteral]) {
            return Err(parser.error("Expected template string"));
        }

        parser.parse_interpolated_string()
    }
}
