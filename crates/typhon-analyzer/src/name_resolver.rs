//! Name resolution pass.

mod declarations;
mod expressions;
mod modules;
mod resolver;
mod statements;

pub use resolver::NameResolver;
