//! Parser-local snapshot tests for representative AST and diagnostic shapes.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{
    ParserSourceFixture,
    SnapshotRendererFixture,
    parser,
    parser_source,
    snapshot_renderer,
};
use insta::assert_snapshot;
use typhon_parser::parser::Parser;

// Grammar: `module ::= {statement}` and `suite ::= NEWLINE INDENT {statement} DEDENT`.
// Statement/expression spans exclude the following newline; the module spans the whole source.
#[rstest::rstest]
#[case::final_eof_dedent_one_suite("modules", "function")]
#[case::final_eof_dedent_nested_suite("modules", "nested")]
#[case::representative_mixed_module("modules", "mixed_declarations")]
fn snapshots_parser_ast_shape(
    snapshot_renderer: SnapshotRendererFixture,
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
    let rendered = snapshot_renderer.render_ast_shape(parser.ast(), module_id);
    let snapshot_name = format!("parser_ast__{family}__{fixture_name}");

    assert_snapshot!(snapshot_name, rendered);
}

// Grammar: `function_declaration` requires the `-> type_annotation` return annotation.
#[rstest::rstest]
#[case::function_missing_return_annotation("declarations", "function_missing_return_annotation")]
fn snapshots_parser_diagnostic_shape(
    snapshot_renderer: SnapshotRendererFixture,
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
    let rendered = snapshot_renderer.render_parse_error(&error);
    let snapshot_name = format!("parser_diagnostic__{family}__{fixture_name}");

    assert_snapshot!(snapshot_name, rendered);
}
