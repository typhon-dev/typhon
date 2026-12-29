//! A workspace with a single open document for language-server tests.

use std::sync::Arc;

use parking_lot::RwLock;
use url::Url;

use crate::document::DocumentManager;

#[rstest::fixture]
pub(crate) fn open_document() -> (Arc<RwLock<DocumentManager>>, Url) {
    let mut document_manager = DocumentManager::new();
    let uri = Url::parse("file:///test.ty").unwrap();
    let content = r"
def add(a: int, b: int) -> int:
    return a + b

let x: int = 10
let y: int = 20
let result = add(x, y)
";

    document_manager.add_document(uri.clone(), content, 1);

    (Arc::new(RwLock::new(document_manager)), uri)
}
