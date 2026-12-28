//! Test fixtures and utilities for the typhon-analyzer test suite.

#![allow(dead_code)]
#![allow(unreachable_pub)]
#![allow(unused_imports)]

#[path = "fixtures/ast.rs"]
mod ast;

#[path = "fixtures/semantics.rs"]
pub mod semantics;

pub use ast::{ASTFixtureBuilder, AnalyzerAST};
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![bitflags, rstest, rustc_hash, thiserror, typhon_analyzer];
