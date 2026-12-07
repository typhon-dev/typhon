//! Parser fixtures for parser integration tests.

use std::{fs, path, sync};

use rstest::fixture;
use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

#[derive(Clone, Debug)]
pub struct ParserSource {
    pub file_path: String,
    pub text: &'static str,
}

#[fixture]
pub fn parser(
    #[default("")] text: &'static str,
    #[default("test.ty".to_string())] file_path: String,
) -> Parser<'static> {
    let mut source_manager = SourceManager::new();
    let file_id = source_manager.add_file(file_path, text.to_string());

    Parser::new(text, file_id, sync::Arc::new(source_manager))
}

#[fixture]
pub fn source(
    #[default("modules")] family: &'static str,
    #[default("")] name: &'static str,
) -> ParserSource {
    let relative_path = path::PathBuf::from("tests")
        .join("fixtures")
        .join("data")
        .join(family)
        .join(format!("{name}.ty"));
    let fixture_path = path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&relative_path);

    assert!(fixture_path.exists(), "parser fixture {} should exist", fixture_path.display());

    let source_result = fs::read_to_string(&fixture_path);

    assert!(source_result.is_ok(), "failed to read parser fixture {}", fixture_path.display());

    let source_text = source_result.unwrap_or_default();
    let text: &'static str = Box::leak(source_text.into_boxed_str());

    ParserSource { file_path: relative_path.to_string_lossy().into_owned(), text }
}
