//! MIR inputs and isolated SSA state for optimizer unit tests.
use typhon_mir::function::{MirFunction, MirLocal};
use typhon_mir::types::MirType;
use typhon_source::types::Span;

use crate::passes::VariableRenamer;

/// Start an integer function whose control flow is supplied by the test.
#[rstest::fixture]
pub fn mir_function() -> MirFunction {
    MirFunction {
        name: "test".to_string(),
        params: vec![],
        return_type: MirType::Int,
        locals: vec![],
        blocks: vec![],
        captures: vec![],
        span: Span::default(),
    }
}

/// Provide the mutable integer local used by SSA definition tests.
#[rstest::fixture]
pub fn mir_local() -> MirLocal {
    MirLocal { name: Some("x".to_string()), ty: MirType::Int, mutable: true }
}

/// Start each test with empty value stacks and no tracked definitions.
#[rstest::fixture]
pub fn variable_renamer() -> VariableRenamer {
    VariableRenamer::new()
}
