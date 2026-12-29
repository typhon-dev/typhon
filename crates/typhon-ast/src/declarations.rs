//! Declaration node types.

mod classes;
mod functions;
mod types;
mod variables;

pub use classes::ClassDecl;
pub use functions::{AsyncFunctionDecl, FunctionDecl};
pub use types::TypeDecl;
pub use variables::VariableDecl;
