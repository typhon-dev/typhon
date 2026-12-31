//! Type checking and definite assignment for annotated targets.

#[expect(dead_code, reason = "Shared AST builders are used selectively by each test target.")]
#[path = "fixtures/ast.rs"]
pub mod fixtures;

use fixtures::{FunctionPairFixture, function_pair};
use typhon_analyzer::analysis;
use typhon_analyzer::error::SemanticError;
use typhon_analyzer::types::Type;

#[rstest::rstest]
fn checks_annotated_attribute_type(mut function_pair: FunctionPairFixture) {
    let receiver = function_pair.builder.assignment_int("obj", 1);
    let value = function_pair.builder.int_literal(7);
    let assignment = function_pair.builder.annotated_attribute("obj", "str", value);
    let returned = function_pair.builder.return_var("obj");
    let input = function_pair.finish(vec![receiver, assignment, returned]);
    let errors = analysis::analyze_module(&input.ast, input.module_id).unwrap_err();
    let [SemanticError::TypeMismatch { expected, found, .. }] = errors.as_slice() else {
        panic!("wrong diagnostics: {errors:?}");
    };

    assert_eq!(**expected, Type::Str);
    assert_eq!(**found, Type::Int);
}

#[rstest::rstest]
#[case::initialized(true)]
#[case::uninitialized(false)]
fn checks_annotated_target(mut function_pair: FunctionPairFixture, #[case] initialized: bool) {
    let value = initialized.then(|| function_pair.builder.int_literal(7));
    let assignment = function_pair.builder.annotated_name("answer", "int", value);
    let returned = function_pair.builder.return_var("answer");
    let input = function_pair.finish(vec![assignment, returned]);
    let result = analysis::analyze_module(&input.ast, input.module_id);

    if initialized {
        assert!(result.is_ok(), "{result:?}");
    } else {
        let errors = result.expect_err("an annotation alone must not initialize a binding");
        let [SemanticError::UseBeforeAssignment { name, .. }] = errors.as_slice() else {
            panic!("wrong diagnostics: {errors:?}");
        };

        assert_eq!(name, "answer");
    }
}

#[rstest::rstest]
#[case::with_initializer(true)]
#[case::without_initializer(false)]
fn rejects_conflicting_binding_annotation(
    mut function_pair: FunctionPairFixture,
    #[case] initialized: bool,
) {
    let original = function_pair.builder.assignment_int("answer", 42);
    let value = initialized.then(|| function_pair.builder.bool_literal(true));
    let assignment = function_pair.builder.annotated_name("answer", "bool", value);
    let returned = function_pair.builder.return_var("answer");
    let input = function_pair.finish(vec![original, assignment, returned]);
    let errors = analysis::analyze_module(&input.ast, input.module_id).unwrap_err();
    let [SemanticError::TypeMismatch { expected, found, .. }] = errors.as_slice() else {
        panic!("wrong diagnostics: {errors:?}");
    };

    assert_eq!(**expected, Type::Int);
    assert_eq!(**found, Type::Bool);
}
