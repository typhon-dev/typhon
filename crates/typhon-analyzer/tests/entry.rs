//! Standalone executable entry selection after ordinary analysis.

#[path = "fixtures/entry.rs"]
pub mod fixtures;

use fixtures::{DECLARATION, EntryFixture, Form, MODULE, STATEMENT, entry};
use typhon_analyzer::analysis;
use typhon_macros::unused_deps;
use typhon_source::types::Span;

#[cfg(test)]
unused_deps![bitflags, rustc_hash, thiserror];

#[rstest::rstest]
fn ordinary_analysis_rejects_duplicate_main(#[with(Form::Duplicate)] entry: EntryFixture) {
    let errors =
        analysis::analyze_module(&entry.ast, entry.module).expect_err("duplicate declaration");

    assert!(
        errors
            .iter()
            .any(|error| error.span() == Some(STATEMENT) && error.to_string().contains("main")),
        "{errors:?}"
    );
}

#[rstest::rstest]
#[case::boolean_result(Form::Boolean, DECLARATION, "int")]
#[case::explicit_invocation(Form::Call, STATEMENT, "main()")]
#[case::async_main(Form::Async, DECLARATION, "synchronous")]
#[case::helper_decorator(Form::DecoratedHelper, DECLARATION, "decorator")]
#[case::helper_default(Form::DefaultHelper, DECLARATION, "default")]
#[case::while_loop(Form::While, STATEMENT, "while")]
#[case::generator_main(Form::Generator, DECLARATION, "generator")]
#[case::library_only(Form::Missing, MODULE, "main")]
#[case::main_parameter(Form::Parameter, DECLARATION, "parameter")]
#[case::module_statement(Form::Trailing, STATEMENT, "module")]
#[case::missing_annotation(Form::Unannotated, DECLARATION, "int")]
fn rejects_invalid_entry(
    #[case] form: Form,
    #[case] span: Span,
    #[case] reason: &str,
    #[with(form)] entry: EntryFixture,
) {
    let context = analysis::analyze_module(&entry.ast, entry.module)
        .expect("ordinary analysis remains independent");
    let error =
        analysis::validate_entry(&entry.ast, entry.module, &context).expect_err("invalid entry");

    assert_eq!(error.span(), Some(span), "{form:?}");
    assert!(error.to_string().contains(reason), "{error}");
}

#[rstest::rstest]
#[case::integer(Form::Valid)]
#[case::none_result(Form::NoneResult)]
fn selects_local_main(#[case] form: Form, #[with(form)] entry: EntryFixture) {
    let context = analysis::analyze_module(&entry.ast, entry.module).expect("valid module");

    assert_eq!(
        analysis::validate_entry(&entry.ast, entry.module, &context).expect("valid entry"),
        entry.declaration,
        "{form:?}"
    );
}
