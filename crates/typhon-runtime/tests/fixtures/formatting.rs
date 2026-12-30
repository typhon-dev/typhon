//! Shared child list that tests can borrow to detect unintended traversal.

use std::{cell, rc};

use typhon_runtime::object::Value;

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
