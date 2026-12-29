//! Shared child list that tests can borrow to detect unintended traversal.

use std::{cell, rc};

use typhon_runtime::object::Value;

#[rstest::fixture]
pub(super) fn element() -> rc::Rc<cell::RefCell<Vec<Value>>> {
    rc::Rc::new(cell::RefCell::new(vec![]))
}
