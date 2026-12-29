//! Isolated SSA state for variable-renaming tests.

use crate::passes::VariableRenamer;

/// Start each test with empty value stacks and a fresh value counter.
#[rstest::fixture]
pub fn renamer() -> VariableRenamer {
    VariableRenamer::new()
}
