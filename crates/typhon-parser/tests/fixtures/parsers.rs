//! Parser construction fixture for parser integration tests.

use std::sync::Arc;

use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

#[rstest::fixture]
pub fn parser(
    #[default("")] text: &'static str,
    #[default("test.ty".to_string())] file_path: String,
) -> Parser<'static> {
    let mut source_manager = SourceManager::new();
    let file_id = source_manager.add_file(file_path, text.to_string());

    Parser::new(text, file_id, Arc::new(source_manager))
}
