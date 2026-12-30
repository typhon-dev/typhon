//! Shared parser and source fixtures for integration-test targets.

#[path = "parsers.rs"]
mod parsers;
#[path = "sources.rs"]
mod sources;

pub use parsers::parser;
pub use sources::{ParserSourceFixture, parser_source};
