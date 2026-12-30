//! Stable parser snapshot rendering.

use std::fmt;
use std::fmt::Write as _;

use typhon_ast::ast::Ast;
use typhon_ast::node::{AstNode, NodeId};
use typhon_lexer::token::TokenKind;
use typhon_parser::diagnostics::ParseError;
use typhon_source::types::{SourceSpan, Span};

#[derive(Clone, Copy, Debug)]
pub struct SnapshotRendererFixture {
    indent: &'static str,
    separator: &'static str,
}

impl SnapshotRendererFixture {
    fn render_ast_node(&self, ast: &Ast, node_id: NodeId, depth: usize, rendered: &mut String) {
        let node = ast
            .get_node(node_id)
            .expect("snapshot traversal should only visit allocated AST nodes");
        let indent = self.indent.repeat(depth);
        let variant = Self::node_variant_name(&node.data);
        let _ = writeln!(
            rendered,
            "{indent}- {variant} kind={:?} span={}",
            node.kind,
            Self::render_span(node.span)
        );

        for child_id in node.data.children() {
            self.render_ast_node(ast, child_id, depth + 1, rendered);
        }
    }

    #[must_use]
    pub fn render_ast_shape(&self, ast: &Ast, root_id: NodeId) -> String {
        let mut rendered = String::new();

        self.render_ast_node(ast, root_id, 0, &mut rendered);

        rendered
    }

    fn render_expected_tokens(&self, tokens: &[TokenKind]) -> String {
        tokens.iter().map(ToString::to_string).collect::<Vec<_>>().join(self.separator)
    }

    #[must_use]
    pub fn render_parse_error(&self, error: &ParseError) -> String {
        match error {
            ParseError::IndentationError { message, span } => {
                format!(
                    "kind: IndentationError\nmessage: {message}\nspan: {}\n",
                    Self::render_source_span(*span)
                )
            }
            ParseError::InvalidLiteral { message, span } => {
                format!(
                    "kind: InvalidLiteral\nmessage: {message}\nspan: {}\n",
                    Self::render_source_span(*span)
                )
            }
            ParseError::InvalidSyntax { message, span } => {
                format!(
                    "kind: InvalidSyntax\nmessage: {message}\nspan: {}\n",
                    Self::render_source_span(*span)
                )
            }
            ParseError::LexicalError { message, span } => {
                format!(
                    "kind: LexicalError\nmessage: {message}\nspan: {}\n",
                    Self::render_source_span(*span)
                )
            }
            ParseError::Other(message) => format!("kind: Other\nmessage: {message}\n"),
            ParseError::UnexpectedEof { expected, span } => {
                format!(
                    "kind: UnexpectedEof\nexpected: {}\nspan: {}\n",
                    self.render_expected_tokens(expected),
                    Self::render_source_span(*span)
                )
            }
            ParseError::UnexpectedToken { expected, span, token_kind } => {
                format!(
                    "kind: UnexpectedToken\ntoken: {token_kind}\nexpected: {}\nspan: {}\n",
                    self.render_expected_tokens(expected),
                    Self::render_source_span(*span)
                )
            }
        }
    }

    fn node_variant_name(node: &dyn fmt::Debug) -> String {
        let debug = format!("{node:?}");

        debug.split([' ', '(']).next().unwrap_or("UnknownNode").to_string()
    }

    fn render_source_span(span: SourceSpan) -> String {
        format!(
            "{}:{}..{}:{} bytes={}..{} file={}",
            span.start.line,
            span.start.column,
            span.end.line,
            span.end.column,
            span.start.offset,
            span.end.offset,
            span.file_id.value()
        )
    }

    fn render_span(span: Span) -> String {
        format!("{}..{}", span.start, span.end)
    }
}

#[rstest::fixture]
pub fn snapshot_renderer() -> SnapshotRendererFixture {
    SnapshotRendererFixture { indent: "  ", separator: ", " }
}
