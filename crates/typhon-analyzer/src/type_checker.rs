//! Type checking pass.

mod checker;
mod declarations;
mod modules;
mod selection;
mod statements;

pub use checker::TypeChecker;
pub use selection::literal_truthiness;
