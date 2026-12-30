//! Shared child list that tests can borrow to detect unintended traversal.

use std::{cell, rc};

use typhon_runtime::object::Value;

pub(crate) enum Collection {
    Dict(Vec<(&'static str, Value)>),
    List(Vec<Value>),
}

impl Collection {
    pub(crate) fn into_value(self) -> Value {
        match self {
            Self::Dict(entries) => Value::Dict(rc::Rc::new(cell::RefCell::new(
                entries.into_iter().map(|(key, value)| (key.to_owned(), value)).collect(),
            ))),
            Self::List(values) => Value::List(rc::Rc::new(cell::RefCell::new(values))),
        }
    }
}

#[derive(Default)]
pub(crate) struct ElementFixture(rc::Rc<cell::RefCell<Vec<Value>>>);

impl ElementFixture {
    pub(super) fn borrow_mut(&self) -> cell::RefMut<'_, Vec<Value>> {
        self.0.borrow_mut()
    }

    pub(super) fn value(&self) -> Value {
        Value::List(rc::Rc::clone(&self.0))
    }
}

#[rstest::fixture]
pub(super) fn element() -> ElementFixture {
    ElementFixture::default()
}

#[rstest::fixture]
pub(crate) fn value(#[default(Collection::List(vec![]))] collection: Collection) -> Value {
    collection.into_value()
}
