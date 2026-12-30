//! Basic identifier node types.

use std::fmt;

use crate::node::{AstNode, NodeKind};
use crate::symbols::{Interner, SymbolId};

/// A unified identifier node in the AST.
///
/// Represents any identifier in the source code. Naming convention information
/// (private, constant, mangled) is computed from the name string itself rather
/// than encoded in separate types.
///
/// # Examples
/// - Simple: `variable`, `function_name`
/// - Private: `_private_var`, `_internal_function`
/// - Constant: `MAX_SIZE`, `PI`, `DEFAULT_VALUE`
/// - Private constant: `_MAX_RETRY_COUNT`, `_DEFAULT_TIMEOUT`
/// - Mangling candidate: `__attribute`, `__method`
/// - Dunder: `__init__`, `__main__`
#[derive(Copy, Debug, Clone)]
pub struct BasicIdent {
    /// The ID of the interned identifier name
    pub name: SymbolId,
}

impl BasicIdent {
    /// Creates a new identifier.
    #[must_use]
    pub const fn new(name: SymbolId) -> Self {
        Self { name }
    }

    /// Tests for uppercase letters, underscores and numbers, with at least one alphabetic
    /// character.
    #[must_use]
    pub fn is_const_with(self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_const_name)
    }

    /// Tests for a nonempty name between two pairs of underscores.
    ///
    /// Examples: `__init__`, `__repr__`, `__add__`
    #[must_use]
    pub fn is_dunder_with(self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_dunder_name)
    }

    /// Returns true if this is a mangled identifier (starts with `__` but doesn't end with `__`).
    ///
    /// This checks the spelling only, not whether the name occurs in a class.
    #[must_use]
    pub fn is_mangled_with(self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_mangled_name)
    }

    /// Returns true if this is a private constant (private + constant naming).
    #[must_use]
    pub fn is_private_const_with(self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(|name| is_private_name(name) && is_const_name(name))
    }

    /// Returns true if this is a private identifier (starts with single underscore).
    #[must_use]
    pub fn is_private_with(self, interner: &Interner) -> bool {
        interner.get(self.name).is_some_and(is_private_name)
    }
}

impl AstNode for BasicIdent {
    fn kind(&self) -> NodeKind {
        NodeKind::Identifier
    }
}

impl fmt::Display for BasicIdent {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.name)
    }
}

fn is_const_name(name: &str) -> bool {
    !name.is_empty()
        && name.chars().all(|c| c.is_uppercase() || c == '_' || c.is_numeric())
        && name.chars().any(char::is_alphabetic)
}

fn is_dunder_name(name: &str) -> bool {
    name.starts_with("__") && name.ends_with("__") && name.len() > 4
}

fn is_mangled_name(name: &str) -> bool {
    name.starts_with("__") && !name.ends_with("__")
}

fn is_private_name(name: &str) -> bool {
    name.starts_with('_') && !name.starts_with("__")
}

#[cfg(test)]
mod tests {
    use super::BasicIdent;
    use crate::expressions::VariableExpr;
    use crate::symbols::{Interner, SymbolId};

    #[rstest::rstest]
    #[case::ordinary(Some("value"), false, false, false)]
    #[case::private(Some("_maintenance"), true, false, false)]
    #[case::mangled(Some("__value"), false, true, false)]
    #[case::single_trailing_underscore(Some("__value_"), false, true, false)]
    #[case::package_entry(Some("__main__"), false, false, true)]
    #[case::package_initializer(Some("__init__"), false, false, true)]
    #[case::unicode_dunder(Some("__π__"), false, false, true)]
    #[case::single_underscore(Some("_"), true, false, false)]
    #[case::overlapping_markers(Some("__"), false, false, false)]
    #[case::empty_dunder_body(Some("____"), false, false, false)]
    #[case::underscore_body(Some("_____"), false, false, true)]
    #[case::empty_string(Some(""), false, false, false)]
    #[case::unresolved_symbol(None, false, false, false)]
    fn classify_name(
        #[case] spelling: Option<&str>,
        #[case] private: bool,
        #[case] mangled: bool,
        #[case] dunder: bool,
    ) {
        let mut interner = Interner::new();
        let name = spelling.map_or(SymbolId::new(0), |text| interner.intern(text));
        let identifier = BasicIdent::new(name);
        let variable = VariableExpr::new(name);

        assert_eq!(identifier.is_private_with(&interner), private);
        assert_eq!(identifier.is_mangled_with(&interner), mangled);
        assert_eq!(identifier.is_dunder_with(&interner), dunder);
        assert_eq!(variable.is_private_with(&interner), private);
        assert_eq!(variable.is_mangled_with(&interner), mangled);
        assert_eq!(variable.is_dunder_with(&interner), dunder);
    }

    #[rstest::rstest]
    #[case::uppercase("MAX_2", true, false)]
    #[case::private_uppercase("_MAX_2", true, true)]
    #[case::unicode_uppercase("_Δ", true, true)]
    #[case::mixed_case("_Max", false, false)]
    #[case::no_letters("_123", false, false)]
    #[case::mangled_uppercase("__MAX", true, false)]
    fn constant_spelling(
        #[case] spelling: &str,
        #[case] constant: bool,
        #[case] private_const: bool,
    ) {
        let mut interner = Interner::new();
        let name = interner.intern(spelling);
        let identifier = BasicIdent::new(name);
        let variable = VariableExpr::new(name);

        assert_eq!(identifier.is_const_with(&interner), constant);
        assert_eq!(identifier.is_private_const_with(&interner), private_const);
        assert_eq!(variable.is_const_with(&interner), constant);
    }
}
