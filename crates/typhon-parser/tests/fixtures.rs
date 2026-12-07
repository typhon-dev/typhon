//! Test fixtures and utilities for the typhon-parser test suite.

#![allow(dead_code)]
#![allow(unreachable_pub)]
#![allow(unused_imports)]

use criterion as _;
use thiserror as _;
use typhon_ast as _;
use typhon_lexer as _;
use typhon_source as _;

#[path = "fixtures/parsers.rs"]
mod parsers;

pub use parsers::parser;
