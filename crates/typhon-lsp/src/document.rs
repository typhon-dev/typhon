//! Document management for the Typhon Language Server.

use std::collections::HashMap;
use std::ops::Range as StdRange;

use ropey::Rope;
use tower_lsp::lsp_types::{Position, Range, Url};

/// Represents a text document in the editor.
#[derive(Debug)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "This internal LSP API is deliberately restricted to the crate."
)]
pub(crate) struct Document {
    /// Document content as a rope data structure for efficient editing
    content: Rope,
    /// Version of the document
    version: i32,
}

impl Document {
    /// Creates a new document with the given URI, text, and version.
    pub(crate) fn new(text: &str, version: i32) -> Self {
        Self { content: Rope::from_str(text), version }
    }

    /// Converts a byte offset to a Position (line, character) in the document.
    pub(crate) fn byte_offset_to_position(&self, offset: usize) -> Position {
        let line_idx = self.content.byte_to_line(offset);
        let line = self.content.line(line_idx);
        let line_start_byte = self.content.line_to_byte(line_idx);
        let char_idx = line.byte_to_char(offset - line_start_byte);

        Position::new(
            u32::try_from(line_idx).unwrap_or(u32::MAX),
            u32::try_from(char_idx).unwrap_or(u32::MAX),
        )
    }

    /// Converts a Position (line, character) to a byte offset in the document.
    pub(crate) fn position_to_byte_offset(&self, position: Position) -> Option<usize> {
        let line_idx = position.line as usize;
        let char_idx = position.character as usize;

        if line_idx >= self.content.len_lines() {
            return None;
        }

        let line = self.content.line(line_idx);

        if char_idx > line.len_chars() {
            return None;
        }

        let byte_offset = line.char_to_byte(char_idx);
        let line_start_byte = self.content.line_to_byte(line_idx);

        Some(line_start_byte + byte_offset)
    }

    /// Converts a span (byte range) to an LSP range.
    pub(crate) fn range_from_span(&self, span: StdRange<usize>) -> Range {
        let start = self.byte_offset_to_position(span.start);
        let end = self.byte_offset_to_position(span.end);

        Range::new(start, end)
    }

    /// Replaces the entire document content.
    pub(crate) fn replace(&mut self, text: &str, version: i32) {
        // Update version
        self.version = version;
        // Replace content
        self.content = Rope::from_str(text);
    }

    /// Returns the text of the document as a `String`.
    ///
    /// `ropey::Rope` does not expose a contiguous `&str` accessor (its internal storage is
    /// rope-based), so this allocates a fresh `String` from the rope's chunks. Callers
    /// that need to repeatedly read the same document should cache the returned `String`.
    pub(crate) fn text(&self) -> String {
        self.content.to_string()
    }

    /// Updates the document with a change at the given range.
    pub(crate) fn update(&mut self, range: Range, text: &str, version: i32) {
        // Update version
        self.version = version;

        // Get the start and end byte offsets
        let start_offset = self.position_to_byte_offset(range.start);
        let end_offset = self.position_to_byte_offset(range.end);

        // Delete the range and insert the new text
        if let (Some(start), Some(end)) = (start_offset, end_offset) {
            let byte_range = start..end;

            self.content.remove(byte_range);
            self.content.insert(start, text);
        }
    }

    /// Returns the current version of the document.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "Document versions remain tracked; tests inspect them directly."
        )
    )]
    pub(crate) const fn version(&self) -> i32 {
        self.version
    }
}

/// Manages documents in the LSP server.
#[derive(Debug)]
#[expect(
    clippy::redundant_pub_crate,
    reason = "This internal LSP API is deliberately restricted to the crate."
)]
pub(crate) struct DocumentManager {
    /// Map of document URIs to Document instances
    documents: HashMap<Url, Document>,
}

impl DocumentManager {
    /// Creates a new document manager.
    pub(crate) fn new() -> Self {
        Self { documents: HashMap::new() }
    }

    /// Adds a document to the manager.
    pub(crate) fn add_document(&mut self, uri: Url, text: &str, version: i32) {
        self.documents.insert(uri, Document::new(text, version));
    }

    /// Gets a document by URI.
    pub(crate) fn get_document(&self, uri: &Url) -> Option<&Document> {
        self.documents.get(uri)
    }

    /// Removes a document from the manager.
    pub(crate) fn remove_document(&mut self, uri: &Url) {
        self.documents.remove(uri);
    }

    /// Replaces the entire content of a document.
    pub(crate) fn replace_document(&mut self, uri: &Url, text: &str, version: i32) {
        if let Some(doc) = self.documents.get_mut(uri) {
            doc.replace(text, version);
        }
    }

    /// Updates a document with a change at the given range.
    pub(crate) fn update_document(&mut self, uri: &Url, range: Range, text: &str, version: i32) {
        if let Some(doc) = self.documents.get_mut(uri) {
            doc.update(range, text, version);
        }
    }
}
