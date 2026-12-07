//! Test fixtures and utilities for the typhon-analyzer test suite.

#![allow(dead_code)]
#![allow(unreachable_pub)]
#![allow(unused_imports)]

#[cfg(test)]
use {bitflags as _, rstest as _, rustc_hash as _, thiserror as _, typhon_analyzer as _};

#[path = "fixtures/ast.rs"]
mod ast;

#[path = "fixtures/semantics.rs"]
pub mod semantics;

pub use ast::{ASTFixtureBuilder, AnalyzerAST};
