//! Parser fixtures for parser integration tests.

use std::sync::Arc;

use rstest::fixture;
use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

#[fixture]
#[rustfmt::skip]
pub fn parser(#[default("")] source: &'static str) -> Parser<'static> {
    let mut source_manager = SourceManager::new();
    let file_id = source_manager.add_file("test.ty".to_string(), source.to_string());

    Parser::new(source, file_id, Arc::new(source_manager))
}
