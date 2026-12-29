//! Type annotation node types.

mod callable;
mod generic;
mod literals;
mod tuples;
mod unions;

pub use callable::CallableType;
pub use generic::GenericType;
pub use literals::LiteralType;
pub use tuples::TupleType;
pub use unions::UnionType;
