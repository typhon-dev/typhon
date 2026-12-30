//! Fresh type storage for type-system tests.

use typhon_analyzer::types::TypeEnvironment;

#[rstest::fixture]
pub(crate) fn type_environment() -> TypeEnvironment {
    TypeEnvironment::new()
}
