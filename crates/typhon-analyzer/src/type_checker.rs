//! Type checking pass.

mod checker;
mod declarations;
mod modules;
mod statements;

pub use checker::TypeChecker;
