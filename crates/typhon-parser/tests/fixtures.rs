//! Test fixtures and utilities for the typhon-parser test suite.

#![allow(dead_code)]
#![allow(unreachable_pub)]
#![allow(unused_imports)]

#[path = "fixtures/parsers.rs"]
mod parsers;

pub use parsers::{ParserSource, parser, source};
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![criterion, insta, thiserror, typhon_ast, typhon_lexer, typhon_source];
