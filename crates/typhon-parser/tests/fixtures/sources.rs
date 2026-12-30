//! Static source-file provider for parser integration tests.

use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct ParserSourceFixture {
    pub file_path: String,
    pub text: &'static str,
}

#[rstest::fixture]
pub fn parser_source(
    #[default("modules")] family: &'static str,
    #[default("")] name: &'static str,
) -> ParserSourceFixture {
    let relative_path = PathBuf::from("tests")
        .join("fixtures")
        .join("data")
        .join(family)
        .join(format!("{name}.ty"));
    let fixture_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&relative_path);

    assert!(fixture_path.exists(), "parser fixture {} should exist", fixture_path.display());

    let source_result = fs::read_to_string(&fixture_path);

    assert!(source_result.is_ok(), "failed to read parser fixture {}", fixture_path.display());

    let source_text = source_result.unwrap_or_default();
    let text: &'static str = Box::leak(source_text.into_boxed_str());

    ParserSourceFixture { file_path: relative_path.to_string_lossy().into_owned(), text }
}
