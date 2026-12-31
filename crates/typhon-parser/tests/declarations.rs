//! Tests for declaration parsing.

#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{ParserSourceFixture, parser, parser_source};
use typhon_ast::declarations::FunctionDecl;
use typhon_ast::identifiers::ParameterIdent;
use typhon_ast::node::{AnyNode, NodeKind};
use typhon_parser::diagnostics::Diagnostic;
use typhon_parser::parser::Parser;

trait DeclarationAssertions {
    fn assert_declaration_matches(
        &mut self,
        fixture_name: &'static str,
        source_text: &'static str,
        expected: fn(&AnyNode) -> bool,
    );

    fn assert_statement_declaration_matches(
        &mut self,
        fixture_name: &'static str,
        source_text: &'static str,
        expected: fn(&AnyNode) -> bool,
    );
}

impl DeclarationAssertions for Parser<'static> {
    fn assert_declaration_matches(
        &mut self,
        fixture_name: &'static str,
        source_text: &'static str,
        expected: fn(&AnyNode) -> bool,
    ) {
        let decl_id = self.parse_declaration().unwrap_or_else(|error| {
            panic!("declaration fixture {fixture_name:?} should parse for {source_text:?}: {error}")
        });
        let node = self.ast().get_node(decl_id).expect("declaration node should exist");

        assert_eq!(node.kind, NodeKind::Declaration);
        assert!(expected(&node.data), "unexpected node for {fixture_name:?}");
    }

    fn assert_statement_declaration_matches(
        &mut self,
        fixture_name: &'static str,
        source_text: &'static str,
        expected: fn(&AnyNode) -> bool,
    ) {
        let decl_id = self.parse_statement().unwrap_or_else(|error| {
        panic!(
            "statement declaration fixture {fixture_name:?} should parse for {source_text:?}: {error}"
        )
    });
        let node = self.ast().get_node(decl_id).expect("declaration node should exist");

        assert_eq!(node.kind, NodeKind::Declaration);
        assert!(expected(&node.data), "unexpected node for {fixture_name:?}");
    }
}

#[rstest::rstest]
fn function_owns_decorators_in_source_order(
    #[from(parser_source)]
    #[with("declarations", "function_stacked_decorators")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let id = parser.parse_declaration().unwrap();
    let ast = parser.ast();
    let function = ast.get_as::<FunctionDecl>(id).unwrap();
    let decorators: Vec<_> = function
        .decorators
        .iter()
        .map(|&decorator| {
            let span = ast.get_node(decorator).unwrap().span;

            (&source.text[span.start..span.end], ast.get_parent(decorator))
        })
        .collect();

    assert_eq!(decorators, [("decorator_one", Some(id)), ("decorator_two", Some(id))]);
}

// Grammar: optional `async` prefix in `function_declaration`.
#[rstest::rstest]
#[case::awaiting_body("async_function_awaiting_body")]
#[case::empty_body("async_function_empty_body")]
fn parses_async_function_declarations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    parser.assert_statement_declaration_matches(fixture_name, source.text, |data| {
        matches!(data, AnyNode::AsyncFunctionDecl(_))
    });
}

// Grammar: `class_declaration` in section 3.
#[rstest::rstest]
#[case::decorated_class("class_decorated")]
#[case::empty_class("class_empty")]
#[case::initializer_assignment("class_initializer_assignment")]
#[case::method_body("class_method_body")]
#[case::multiple_bases("class_multiple_bases")]
#[case::single_base("class_single_base")]
fn parses_class_declarations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    parser.assert_declaration_matches(fixture_name, source.text, |data| {
        matches!(data, AnyNode::ClassDecl(_))
    });
}

// Grammar: `function_declaration` and `parameters` in section 3.
#[rstest::rstest]
#[case::default_parameter("function_default_parameter")]
#[case::empty_parameters("function_empty_parameters")]
#[case::keyword_only_parameters("function_keyword_only_parameters")]
#[case::positional_only_parameters("function_positional_only_parameters")]
#[case::positional_parameters("function_positional_parameters")]
#[case::single_decorator("function_single_decorator")]
#[case::stacked_decorators("function_stacked_decorators")]
#[case::typed_return("function_typed_return")]
#[case::variadic_parameters("function_variadic_parameters")]
fn parses_function_declarations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    parser.assert_declaration_matches(fixture_name, source.text, |data| {
        matches!(data, AnyNode::FunctionDecl(_))
    });
}

// Grammar: `type_declaration` in section 3.
#[rstest::rstest]
#[case::list_alias("type_list_alias")]
fn parses_type_declarations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    parser.assert_statement_declaration_matches(fixture_name, source.text, |data| {
        matches!(data, AnyNode::TypeDecl(_))
    });
}

// Grammar: typed assignment syntax is parsed as a declaration-flavored statement.
#[rstest::rstest]
#[case::typed_initializer("variable_typed_initializer")]
#[case::typed_without_initializer("variable_typed_without_initializer")]
fn parses_variable_declarations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    parser.assert_statement_declaration_matches(fixture_name, source.text, |data| {
        matches!(data, AnyNode::VariableDecl(_))
    });
}

#[rstest::rstest]
fn preserves_parameter_boundaries_and_defaults(
    #[from(parser_source)]
    #[with("declarations", "parameter_boundaries")]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let root = parser.parse_declaration().unwrap();
    let ast = parser.ast();
    let function = ast.get_as::<FunctionDecl>(root).unwrap();
    let parameters: Vec<_> = function
        .parameters
        .iter()
        .map(|&id| {
            let param = ast.get_as::<ParameterIdent>(id).unwrap();
            let span = ast.get_node(id).unwrap().span;

            (
                &source.text[span.start..span.end],
                param.positional_only,
                param.keyword_only,
                param.var_keyword,
                param.default_value.is_some(),
            )
        })
        .collect();

    assert_eq!(parameters, [
        ("a: int = 1", true, false, false, true),
        ("b: int = 2", false, false, false, true),
        ("c: int = 3", false, true, false, true),
        ("d: int", false, true, false, false),
        ("**kw: int", false, false, true, false),
    ]);
    assert!(function.parameters.iter().all(|&id| ast.get_parent(id) == Some(root)));
    assert!(parser.diagnostics().is_empty());
}

// Grammar: a terminal `/` in `parameter_list` does not require a following comma.
#[rstest::rstest]
#[case::without_comma("function_terminal_positional_only")]
#[case::with_comma("function_terminal_positional_only_comma")]
fn preserves_terminal_positional_only_parameter(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let declaration_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!("declaration {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let declaration = parser.ast().get_as::<FunctionDecl>(declaration_id).expect("function node");

    assert_eq!(declaration.parameters.len(), 1);

    let parameter =
        parser.ast().get_as::<ParameterIdent>(declaration.parameters[0]).expect("parameter node");

    assert!(parameter.positional_only);
    assert!(!parameter.keyword_only);
    assert!(!parameter.var_positional);
    assert!(!parameter.var_keyword);
}

#[rstest::rstest]
#[case::variadic_keyword("function_positional_only_keyword_capture", true)]
#[case::ordinary_keyword_only("function_positional_only_keyword_parameter", false)]
fn preserves_variadic_keyword_parameter_mode(
    #[case] fixture_name: &'static str,
    #[case] expected_capture: bool,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let declaration_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!("declaration {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let declaration = parser.ast().get_as::<FunctionDecl>(declaration_id).expect("function node");

    assert_eq!(declaration.parameters.len(), 2);

    let first =
        parser.ast().get_as::<ParameterIdent>(declaration.parameters[0]).expect("first parameter");
    let options = parser
        .ast()
        .get_as::<ParameterIdent>(declaration.parameters[1])
        .expect("options parameter");

    assert!(first.positional_only);
    assert!(!first.var_keyword);
    assert!(!first.var_positional);
    assert_eq!(options.var_keyword, expected_capture);
    assert_eq!(options.keyword_only, !expected_capture);
    assert!(!options.positional_only);
    assert!(!options.var_positional);
}

#[rstest::rstest]
#[case::variadic_before_keyword_only("function_variadic_keyword_only_parameters", true)]
#[case::fixed_before_keyword_only("function_fixed_keyword_only_parameters", false)]
fn preserves_variadic_parameter_mode(
    #[case] fixture_name: &'static str,
    #[case] expected_variadic: bool,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let declaration_id = parser.parse_declaration().unwrap_or_else(|error| {
        panic!("declaration {fixture_name:?} should parse for {:?}: {error}", source.text)
    });
    let declaration = parser.ast().get_as::<FunctionDecl>(declaration_id).expect("function node");

    assert_eq!(declaration.parameters.len(), 3);

    let parameters = declaration
        .parameters
        .iter()
        .map(|&id| parser.ast().get_as::<ParameterIdent>(id).expect("parameter node"))
        .collect::<Vec<_>>();

    assert!(!parameters[0].var_positional);
    assert!(!parameters[0].var_keyword);
    assert_eq!(parameters[1].var_positional, expected_variadic);
    assert!(!parameters[1].keyword_only);
    assert!(!parameters[1].var_keyword);
    assert!(!parameters[2].var_positional);
    assert!(parameters[2].keyword_only);
    assert!(!parameters[2].var_keyword);
}

#[rstest::rstest]
#[case::required_after_default("positional_after_default", "b", "default")]
#[case::default_across_slash("default_before_slash", "b", "default")]
#[case::bare_star_alone("bare_star_only", "*", "keyword-only")]
#[case::bare_star_with_comma("bare_star_trailing_comma", "*", "keyword-only")]
#[case::bare_star_before_capture("bare_star_before_kwargs", "*", "keyword-only")]
#[case::second_varargs("duplicate_varargs", "*", "only one")]
#[case::varargs_after_bare_star("varargs_after_separator", "*", "only one")]
#[case::after_keyword_capture("parameter_after_kwargs", "b", "last")]
#[case::second_keyword_capture("duplicate_kwargs", "**", "last")]
fn rejects_invalid_parameter_order(
    #[case] name: &'static str,
    #[case] token: &str,
    #[case] reason: &str,
    #[from(parser_source)]
    #[with("declarations", name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    let error = Diagnostic::from(parser.parse_declaration().expect_err(name));

    assert_eq!(&source.text[error.span.byte_range()], token);
    assert!(error.message.contains(reason), "{error:?}");
}

// Grammar: `function_declaration` requires parameter and return annotations.
#[rstest::rstest]
#[case::missing_parameter_annotation("function_missing_parameter_annotation")]
#[case::missing_return_annotation("function_missing_return_annotation")]
fn rejects_missing_function_annotations(
    #[case] fixture_name: &'static str,
    #[from(parser_source)]
    #[with("declarations", fixture_name)]
    source: ParserSourceFixture,
    #[with(source.text, source.file_path.clone())] mut parser: Parser<'static>,
) {
    assert!(
        parser.parse_declaration().is_err(),
        "declaration fixture {fixture_name:?} should fail for {:?}",
        source.text
    );
}
