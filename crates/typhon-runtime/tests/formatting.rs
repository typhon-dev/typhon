//! Regression coverage for streaming runtime collection formatting.

#[path = "fixtures/formatting.rs"]
mod fixtures;

use std::{cell, collections, fmt, rc};

use fixtures::element;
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

type Element = rc::Rc<cell::RefCell<Vec<Value>>>;

fn dict<const N: usize>(entries: [(&str, Value); N]) -> Value {
    Value::Dict(rc::Rc::new(cell::RefCell::new(
        entries
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect::<collections::HashMap<_, _>>(),
    )))
}

fn list(values: Vec<Value>) -> Value {
    Value::List(rc::Rc::new(cell::RefCell::new(values)))
}

#[test]
fn test_display_dict_multiple_entries_separated() {
    let value = dict([("a", Value::Int(1)), ("b", Value::Int(2))]);
    let output = value.to_string();

    // HashMap iteration order is intentionally unspecified.
    assert!(matches!(output.as_str(), "{a: 1, b: 2}" | "{b: 2, a: 1}"));
}

#[test]
fn test_display_dict_streams_bounded_chunks() {
    let value =
        dict([("a", Value::String("one".to_owned())), ("b", Value::String("two".to_owned()))]);
    let mut sink = BoundedSink::new(3, usize::MAX);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Ok(()));
    assert!(matches!(sink.output.as_str(), "{a: one, b: two}" | "{b: two, a: one}"));
}

#[test]
fn test_display_list_streams_bounded_chunks() {
    let value = list(vec![Value::String("one".to_owned()), Value::String("two".to_owned())]);
    let mut sink = BoundedSink::new(3, usize::MAX);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Ok(()));
    assert_eq!(sink.output, "[one, two]");
}

#[rstest::rstest]
#[case::list(list(vec![Value::String("one".to_owned())]), "[one")]
#[case::dict(dict([("key", Value::String("one".to_owned()))]), "{key: one")]
fn test_display_closing_delimiter_failure_propagates(#[case] value: Value, #[case] prefix: &str) {
    let mut sink = BoundedSink::new(usize::MAX, prefix.len());

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, prefix);
}

#[rstest::rstest]
#[case::empty(dict([]), "{}")]
#[case::single(dict([("answer", Value::Int(42))]), "{answer: 42}")]
#[case::nested(
    dict([("outer", list(vec![dict([("inner", Value::None)]), list(vec![])]))]),
    "{outer: [{inner: None}, []]}",
)]
fn test_display_dict_empty_single_nested_output(#[case] value: Value, #[case] expected: &str) {
    assert_eq!(value.to_string(), expected);
}

#[rstest::rstest]
#[case::opening_delimiter(0, "")]
#[case::key(1, "{")]
#[case::separator(4, "{key")]
fn test_display_dict_sink_failure_skips_value(
    element: Element,
    #[case] limit: usize,
    #[case] prefix: &str,
) {
    let value = dict([("key", Value::List(rc::Rc::clone(&element)))]);

    // Traversing the value before propagating a sink error would panic.
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, limit);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, prefix);
}

#[rstest::rstest]
#[case::empty(list(vec![]), "[]")]
#[case::single(list(vec![Value::Int(42)]), "[42]")]
#[case::nested(
    list(vec![
        Value::String("word".to_owned()),
        Value::Bool(true),
        Value::Float(1.5),
        Value::None,
        list(vec![Value::Int(2), Value::Int(3)]),
        dict([("key", dict([]))]),
    ]),
    "[word, true, 1.5, None, [2, 3], {key: {}}]",
)]
fn test_display_list_empty_single_nested_output(#[case] value: Value, #[case] expected: &str) {
    assert_eq!(value.to_string(), expected);
}

#[rstest::rstest]
fn test_display_list_immediate_sink_failure_skips_element(element: Element) {
    let value = list(vec![Value::List(rc::Rc::clone(&element))]);
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, 0);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, "");
}

#[rstest::rstest]
fn test_display_list_separator_failure_skips_next_element(element: Element) {
    let value = list(vec![Value::String("one".to_owned()), Value::List(rc::Rc::clone(&element))]);
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, 4);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, "[one");
}

#[rstest::rstest]
fn test_display_nested_sink_failure_propagates_without_traversal(element: Element) {
    let value = dict([(
        "key",
        list(vec![Value::String("one".to_owned()), Value::List(rc::Rc::clone(&element))]),
    )]);
    let _borrow = element.borrow_mut();
    let mut sink = BoundedSink::new(usize::MAX, 10);

    assert_eq!(fmt::write(&mut sink, format_args!("{value}")), Err(fmt::Error));
    assert_eq!(sink.output, "{key: [one");
}
