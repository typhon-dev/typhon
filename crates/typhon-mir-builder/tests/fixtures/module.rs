//! Arena for constructing modules without the frontend.

use typhon_ast::ast::Ast;

/// Start each module with an independent node arena.
#[rstest::fixture]
pub(crate) fn ast() -> Ast {
    Ast::new()
}
