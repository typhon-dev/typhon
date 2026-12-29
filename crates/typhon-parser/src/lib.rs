//! Typed parsing, syntax families, and diagnostics for Typhon source code.

pub mod context;
pub mod diagnostics;
pub mod helpers;
pub mod parser;

mod declarations;
mod expressions;
mod identifiers;
mod modules;
mod patterns;
mod statements;
mod types;

#[cfg(test)]
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![criterion, insta, rstest];
