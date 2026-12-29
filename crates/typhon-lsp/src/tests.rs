//! Tests for the Typhon Language Server.

use std::path::Path;
use std::sync::Arc;

use parking_lot::RwLock;
use tower_lsp::lsp_types::*;
use typhon_source::types::Span;
use url::Url;

use crate::document::DocumentManager;
use crate::fixtures::open_document;
use crate::{handlers, utils};

type OpenDocument = (Arc<RwLock<DocumentManager>>, Url);

#[test]
fn test_file_uri_conversions_preserve_paths() {
    let path = Path::new("/tmp/typhon test.ty");
    let uri = utils::path_to_uri(path);

    assert_eq!(uri.as_str(), "file:///tmp/typhon%20test.ty");
    assert_eq!(utils::uri_to_path(&uri).as_deref(), Some(path));
    assert_eq!(utils::uri_to_path(&Url::parse("https://example.com/test.ty").unwrap()), None);
}

#[test]
fn test_span_and_position_conversions_preserve_ascii_offsets() {
    let source = "first\nsecond";
    let span = Span::new(6, 9);

    assert_eq!(
        utils::span_to_range(source, &span),
        Range::new(Position::new(1, 0), Position::new(1, 3))
    );
    assert_eq!(utils::position_to_byte_offset(source, Position::new(1, 3)), Some(9));
    assert_eq!(utils::position_to_byte_offset(source, Position::new(2, 0)), None);
    assert_eq!(utils::position_to_byte_offset(source, Position::new(1, 7)), None);
}

#[rstest::rstest]
fn test_completion_handler(open_document: OpenDocument) {
    let (document_manager, uri) = open_document;

    // Test completion for 'ad' (should suggest 'add')
    let params = TextDocumentPositionParams {
        text_document: TextDocumentIdentifier { uri },
        position: Position::new(6, 13), // Position just before 'd' in "add(x, y)"
    };
    let completions = handlers::completion_handler(&document_manager.read(), &params).unwrap();

    match completions {
        Some(CompletionResponse::Array(items)) => {
            // Should include at least 'add' in completions
            let has_add = items.iter().any(|item| item.label == "add");

            assert!(has_add, "Completion should include 'add'");
        }
        _ => panic!("Expected completion items"),
    }
}

#[rstest::rstest]
fn test_document_manager(open_document: OpenDocument) {
    let (document_manager, uri) = open_document;

    {
        let dm = document_manager.read();
        let doc = dm.get_document(&uri).unwrap();

        assert_eq!(doc.version(), 1);
        assert!(doc.text().contains("def add"));

        drop(dm);
    }

    // Test update
    {
        let mut dm = document_manager.write();

        dm.update_document(
            &uri,
            Range::new(Position::new(0, 0), Position::new(0, 0)),
            "# Test comment\n",
            2,
        );
    }

    // Verify update
    {
        let dm = document_manager.read();
        let doc = dm.get_document(&uri).unwrap();

        assert_eq!(doc.version(), 2);
        assert!(doc.text().starts_with("# Test comment\n"));

        drop(dm);
    }
}

#[rstest::rstest]
fn test_document_symbol_handler(open_document: OpenDocument) {
    let (document_manager, uri) = open_document;
    let params = DocumentSymbolParams {
        text_document: TextDocumentIdentifier { uri },
        work_done_progress_params: WorkDoneProgressParams::default(),
        partial_result_params: PartialResultParams::default(),
    };
    let symbols =
        handlers::document_symbol_handler(&document_manager.read(), &params.text_document).unwrap();

    // We should get some symbols even if it's just the module itself
    assert!(symbols.is_some(), "Should return some symbols");
}

#[rstest::rstest]
fn test_hover_handler(open_document: OpenDocument) {
    let (document_manager, uri) = open_document;

    // Test hover over 'def' keyword
    let params = TextDocumentPositionParams {
        text_document: TextDocumentIdentifier { uri },
        position: Position::new(1, 2), // Position at 'def' keyword
    };
    let hover = handlers::hover_handler(&document_manager.read(), &params).unwrap();

    match hover {
        Some(hover) => {
            let text = match hover.contents {
                HoverContents::Markup(content) => content.value,
                HoverContents::Scalar(MarkedString::String(s)) => s,
                HoverContents::Scalar(MarkedString::LanguageString(ls)) => ls.value,
                HoverContents::Array(items) => items
                    .into_iter()
                    .map(|item| match item {
                        MarkedString::String(s) => s,
                        MarkedString::LanguageString(ls) => ls.value,
                    })
                    .collect::<Vec<_>>()
                    .join("\n"),
            };

            assert!(text.contains("def"), "Hover should provide info about 'def' keyword");
        }
        None => panic!("Expected hover information"),
    }
}
