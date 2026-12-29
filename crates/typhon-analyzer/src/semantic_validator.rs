//! Semantic validation pass.

mod declarations;
mod modules;
mod statements;
mod validator;

pub use validator::SemanticValidator;
