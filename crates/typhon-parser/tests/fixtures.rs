//! Test fixtures and utilities for the typhon-parser test suite.

#![allow(dead_code)]
#![allow(unreachable_pub)]
#![allow(unused_imports)]

#[cfg(test)]
use {
    criterion as _,
    insta as _,
    thiserror as _,
    typhon_ast as _,
    typhon_lexer as _,
    typhon_source as _,
};

#[path = "fixtures/parsers.rs"]
mod parsers;

pub use parsers::{ParserSource, parser, source};
