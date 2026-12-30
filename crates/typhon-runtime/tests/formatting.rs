//! Regression coverage for streaming runtime collection formatting.

#[path = "fixtures/formatting.rs"]
pub mod fixtures;

use std::fmt;

use fixtures::Collection::{Dict, List};
use fixtures::{Collection, ElementFixture, element, value};
use typhon_runtime::object::Value;

struct BoundedSink {
    failed: bool,
    max_chunk: usize,
    output: String,
    remaining: usize,
}

impl BoundedSink {
    const fn new(max_chunk: usize, remaining: usize) -> Self {
        Self { failed: false, max_chunk, output: String::new(), remaining }
    }
}

impl fmt::Write for BoundedSink {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        assert!(!self.failed, "formatting continued after a sink error");

        if text.len() > self.max_chunk || text.len() > self.remaining {
            self.failed = true;

            return Err(fmt::Error);
        }

        self.output.push_str(text);
        self.remaining -= text.len();

        Ok(())
    }
}

#[rstest::rstest]
#[case::list(List(vec![Value::String("one".to_owned())]), "[one")]
#[case::dict(Dict(vec![("key", Value::String("one".to_owned()))]), "{key: one")]
fn test_display_closing_delimiter_failure_propagates(
    #[case] collection: Collection,
    #[case] prefix: &str,
) {
    let value = collection.into_value();
    let mut sink = BoundedSink::new(usize::MAX, prefix.len());

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, prefix);
}

#[rstest::rstest]
#[case::empty(Dict(vec![]), "{}")]
#[case::single(Dict(vec![("answer", Value::Int(42))]), "{answer: 42}")]
#[case::nested(
    Dict(vec![(
        "outer",
        List(vec![Dict(vec![("inner", Value::None)]).into_value(), List(vec![]).into_value()])
            .into_value(),
    )]),
    "{outer: [{inner: None}, []]}",
)]
fn test_display_dict_empty_single_nested_output(
    #[case] collection: Collection,
    #[case] expected: &str,
) {
    assert_eq!(collection.into_value().to_string(), expected);
}

#[rstest::rstest]
fn test_display_dict_multiple_entries_separated(
    #[with(Dict(vec![("a", Value::Int(1)), ("b", Value::Int(2))]))] value: Value,
) {
    let output = value.to_string();

    // HashMap iteration order is intentionally unspecified.
    assert!(matches!(output.as_str(), "{a: 1, b: 2}" | "{b: 2, a: 1}"));
}

#[rstest::rstest]
#[case::opening_delimiter(0, "")]
#[case::key(1, "{")]
#[case::separator(4, "{key")]
fn test_display_dict_sink_failure_skips_value(
    element: ElementFixture,
    #[case] limit: usize,
    #[case] prefix: &str,
) {
    let value = Dict(vec![("key", element.value())]).into_value();

    // Traversing the value before propagating a sink error would panic.
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, limit);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, prefix);
}

#[rstest::rstest]
fn test_display_dict_streams_bounded_chunks(
    #[with(Dict(vec![("a", Value::String("one".to_owned())), ("b", Value::String("two".to_owned()))]))]
    value: Value,
) {
    let mut sink = BoundedSink::new(3, usize::MAX);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Ok(()));
    assert!(matches!(sink.output.as_str(), "{a: one, b: two}" | "{b: two, a: one}"));
}

#[rstest::rstest]
#[case::empty(List(vec![]), "[]")]
#[case::single(List(vec![Value::Int(42)]), "[42]")]
#[case::nested(
    List(vec![
        Value::String("word".to_owned()),
        Value::Bool(true),
        Value::Float(1.5),
        Value::None,
        List(vec![Value::Int(2), Value::Int(3)]).into_value(),
        Dict(vec![("key", Dict(vec![]).into_value())]).into_value(),
    ]),
    "[word, true, 1.5, None, [2, 3], {key: {}}]",
)]
fn test_display_list_empty_single_nested_output(
    #[case] collection: Collection,
    #[case] expected: &str,
) {
    assert_eq!(collection.into_value().to_string(), expected);
}

#[rstest::rstest]
fn test_display_list_immediate_sink_failure_skips_element(element: ElementFixture) {
    let value = List(vec![element.value()]).into_value();
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, 0);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, "");
}

#[rstest::rstest]
fn test_display_list_separator_failure_skips_next_element(element: ElementFixture) {
    let value = List(vec![Value::String("one".to_owned()), element.value()]).into_value();
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, 4);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, "[one");
}

#[rstest::rstest]
fn test_display_list_streams_bounded_chunks(
    #[with(List(vec![Value::String("one".to_owned()), Value::String("two".to_owned())]))]
    value: Value,
) {
    let mut sink = BoundedSink::new(3, usize::MAX);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Ok(()));
    assert_eq!(sink.output, "[one, two]");
}

#[rstest::rstest]
fn test_display_nested_sink_failure_propagates_without_traversal(element: ElementFixture) {
    let value = Dict(vec![(
        "key",
        List(vec![Value::String("one".to_owned()), element.value()]).into_value(),
    )])
    .into_value();
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, 10);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, "{key: [one");
}
