//! # Typhon Lexer
//!
//! Lexical analysis for the Typhon programming language.
//!
//! This crate converts Typhon source code into a stream of [`Token`](token::Token)s. It uses the
//! [`logos`](https://crates.io/crates/logos) crate for fast tokenization and adds Python-style
//! indentation handling on top: [`TokenKind::Indent`](token::TokenKind::Indent) /
//! [`TokenKind::Dedent`](token::TokenKind::Dedent) generation, implicit and explicit line
//! continuations, implicit string concatenation, soft keywords, and tab/space warnings.
//!
//! Diagnostics ([`LexError`](error::LexError), [`LexWarning`](error::LexWarning)) are accumulated
//! locally on the [`Lexer`](lexer::Lexer) and drained by the consumer (typically the parser)
//! between tokens. This keeps the lexer free
//! of any dependency on the parser's diagnostics module so the dependency graph stays
//! acyclic.
//!
//! ## Example
//!
//! ```rust
//! use typhon_lexer::lexer::Lexer;
//! use typhon_lexer::token::TokenKind;
//! use typhon_source::types::FileId;
//!
//! let mut lexer = Lexer::new("answer = 42\n", FileId::new(1));
//! let kinds: Vec<_> = lexer.by_ref().map(|token| token.kind).collect();
//! assert_eq!(kinds.first(), Some(&TokenKind::Identifier));
//! assert!(lexer.take_errors().is_empty());
//! assert!(lexer.take_warnings().is_empty());
//! ```

pub mod error;
pub mod lexer;
pub mod rules;
pub mod token;
#[cfg(test)]
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![rstest];
