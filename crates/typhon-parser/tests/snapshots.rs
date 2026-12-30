//! Parser-local snapshot tests for representative AST and diagnostic shapes.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use std::fmt;
use std::fmt::Write as _;

use fixtures::{ParserSourceFixture, parser, parser_source};
use insta::assert_snapshot;
use typhon_ast::ast::Ast;
use typhon_ast::node::{AstNode, NodeId};
use typhon_lexer::token::TokenKind;
use typhon_parser::diagnostics::ParseError;
use typhon_parser::parser::Parser;
use typhon_source::types::{SourceSpan, Span};
fn node_variant_name(node: &dyn fmt::Debug) -> String {
    let debug = format!("{node:?}");

    debug.split([' ', '(']).next().unwrap_or("UnknownNode").to_string()
}

fn render_ast_node(ast: &Ast, node_id: NodeId, depth: usize, rendered: &mut String) {
    let node =
        ast.get_node(node_id).expect("snapshot traversal should only visit allocated AST nodes");
    let indent = "  ".repeat(depth);
    let variant = node_variant_name(&node.data);
    let _ = writeln!(
        rendered,
        "{indent}- {variant} kind={:?} span={}",
        node.kind,
        render_span(node.span)
    );

    for child_id in node.data.children() {
        render_ast_node(ast, child_id, depth + 1, rendered);
    }
}

fn render_ast_shape(ast: &Ast, root_id: NodeId) -> String {
    let mut rendered = String::new();

    render_ast_node(ast, root_id, 0, &mut rendered);

    rendered
}

fn render_expected_tokens(tokens: &[TokenKind]) -> String {
    tokens.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
}

fn render_parse_error(error: &ParseError) -> String {
    match error {
        ParseError::IndentationError { message, span } => {
            format!(
                "kind: IndentationError\nmessage: {message}\nspan: {}\n",
                render_source_span(*span)
            )
        }
        ParseError::InvalidLiteral { message, span } => {
            format!(
                "kind: InvalidLiteral\nmessage: {message}\nspan: {}\n",
                render_source_span(*span)
            )
        }
        ParseError::InvalidSyntax { message, span } => {
            format!(
                "kind: InvalidSyntax\nmessage: {message}\nspan: {}\n",
                render_source_span(*span)
            )
        }
        ParseError::LexicalError { message, span } => {
            format!("kind: LexicalError\nmessage: {message}\nspan: {}\n", render_source_span(*span))
        }
        ParseError::Other(message) => format!("kind: Other\nmessage: {message}\n"),
        ParseError::UnexpectedEof { expected, span } => {
            format!(
                "kind: UnexpectedEof\nexpected: {}\nspan: {}\n",
                render_expected_tokens(expected),
                render_source_span(*span)
            )
        }
        ParseError::UnexpectedToken { expected, span, token_kind } => {
            format!(
                "kind: UnexpectedToken\ntoken: {token_kind}\nexpected: {}\nspan: {}\n",
                render_expected_tokens(expected),
                render_source_span(*span)
            )
        }
    }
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

// Grammar: `module ::= {statement}` and `suite ::= NEWLINE INDENT {statement} DEDENT`.
// Statement/expression spans exclude the following newline; the module spans the whole source.
#[rstest::rstest]
#[case::final_eof_dedent_one_suite("modules", "function")]
#[case::final_eof_dedent_nested_suite("modules", "nested")]
#[case::representative_mixed_module("modules", "mixed_declarations")]
fn snapshots_parser_ast_shape(
    #[case] family: &'static str,
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with(family, fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let module_id = parser.parse_module().unwrap_or_else(|error| {
        panic!(
            "parser snapshot fixture {fixture_name:?} at {} should parse: {error}",
            source.file_path
        )
    });
    let rendered = render_ast_shape(parser.ast(), module_id);
    let snapshot_name = format!("parser_ast__{family}__{fixture_name}");

    assert_snapshot!(snapshot_name, rendered);
}

// Grammar: `function_declaration` requires the `-> type_annotation` return annotation.
#[rstest::rstest]
#[case::function_missing_return_annotation("declarations", "function_missing_return_annotation")]
fn snapshots_parser_diagnostic_shape(
    #[case] family: &'static str,
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with(family, fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let Err(error) = parser.parse_declaration() else {
        panic!(
            "parser snapshot fixture {fixture_name:?} at {} should reject a missing return annotation",
            source.file_path
        );
    };
    let rendered = render_parse_error(&error);
    let snapshot_name = format!("parser_diagnostic__{family}__{fixture_name}");

    assert_snapshot!(snapshot_name, rendered);
}
