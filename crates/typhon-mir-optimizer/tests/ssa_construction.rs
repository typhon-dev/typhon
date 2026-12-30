//! Tests for SSA construction pass.
#[path = "fixtures/support.rs"]
pub mod fixtures;

use fixtures::{OptimizationFixture, optimization};
use typhon_mir_optimizer::passes::construct_ssa;

#[rstest::rstest]
fn test_ssa_construction_empty(optimization: OptimizationFixture) {
    let mut func = optimization.create_empty_function("empty");

    // SSA construction should succeed on an empty function
    let result = construct_ssa(&mut func);

    assert!(result.is_ok(), "SSA construction should succeed on empty function: {result:?}");
}

#[rstest::rstest]
fn test_ssa_construction_simple(optimization: OptimizationFixture) {
    let mut func = optimization.create_test_function("simple");

    // SSA construction should succeed on a simple function
    let result = construct_ssa(&mut func);

    assert!(result.is_ok(), "SSA construction should succeed: {result:?}");
}
