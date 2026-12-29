//! Interned symbol identifiers for AST string data.

use std::fmt;

/// A simple string interner for AST-owned names and literal text.
#[derive(Clone, Debug, Default)]
pub struct Interner {
    strings: Vec<String>,
}

impl Interner {
    /// Creates an empty string interner.
    #[must_use]
    pub const fn new() -> Self {
        Self { strings: vec![] }
    }

    /// Creates an empty string interner with the given capacity.
    #[must_use]
    pub fn new_with_capacity(capacity: usize) -> Self {
        Self { strings: Vec::with_capacity(capacity) }
    }

    /// Resolves a symbol identifier to its interned string.
    #[must_use]
    pub fn get(&self, symbol: SymbolId) -> Option<&str> {
        self.strings.get(symbol.index() as usize).map(String::as_str)
    }

    /// Interns a string and returns its stable symbol identifier.
    ///
    /// ## Panics
    ///
    /// Panics if the interner already contains more strings than can be addressed by a
    /// [`SymbolId`].
    pub fn intern(&mut self, value: impl AsRef<str>) -> SymbolId {
        let value = value.as_ref();

        if let Some(index) = self.strings.iter().position(|string| string == value) {
            return SymbolId::new(
                u32::try_from(index)
                    .expect("string interner cannot address more than u32::MAX strings"),
            );
        }

        let index = u32::try_from(self.strings.len())
            .expect("string interner cannot address more than u32::MAX strings");

        self.strings.push(value.to_string());

        SymbolId::new(index)
    }

    /// Returns true if no strings have been interned.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }

    /// Returns the number of interned strings.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.strings.len()
    }
}

/// A compact identifier for an interned string.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SymbolId(u32);

impl SymbolId {
    /// Creates a symbol identifier from its raw index.
    #[must_use]
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the raw symbol table index.
    #[must_use]
    pub const fn index(self) -> u32 {
        self.0
    }
}

impl fmt::Display for SymbolId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "SymbolID({})", self.0)
    }
}
