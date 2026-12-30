//! Lexer output fixtures drain diagnostics after consuming the stream.

use typhon_lexer::error::{LexError, LexWarning};
use typhon_lexer::lexer::Lexer;
use typhon_lexer::token::{Token, TokenKind};

use super::lexers::lexer;
use super::sources::IF_TRUE_PASS;

#[derive(Clone, Copy, Debug)]
pub enum TokenSelection {
    All,
    SourceOnly,
}

#[derive(Debug)]
pub struct DiagnosticsFixture {
    pub errors: Vec<LexError>,
    pub kinds: Vec<TokenKind>,
    pub warnings: Vec<LexWarning>,
}

#[derive(Debug)]
pub struct KindsFixture {
    pub kinds: Vec<TokenKind>,
}

#[derive(Debug)]
pub struct TokensFixture<'src> {
    pub tokens: Vec<Token<'src>>,
}

#[rstest::fixture]
pub fn diagnostics(
    #[default("")] source: &str,
    #[with(source)] mut lexer: Lexer<'_>,
) -> DiagnosticsFixture {
    let _ = source;
    let kinds = lexer.by_ref().map(|token| token.kind).collect();

    DiagnosticsFixture { kinds, errors: lexer.take_errors(), warnings: lexer.take_warnings() }
}

#[rstest::fixture]
pub fn kinds(
    #[default(IF_TRUE_PASS)] source: &str,
    #[with(source)] diagnostics: DiagnosticsFixture,
) -> KindsFixture {
    let _ = source;

    KindsFixture { kinds: diagnostics.kinds }
}

/// First token of a nonempty token stream, after driving the lexer to completion.
#[rstest::fixture]
pub fn token<'src>(
    #[default("x")] source: &'src str,
    #[with(source)] mut lexer: Lexer<'src>,
) -> Token<'src> {
    let first = lexer.next();

    lexer.by_ref().for_each(drop);
    drop(lexer.take_errors());
    drop(lexer.take_warnings());

    first.unwrap_or_else(|| panic!("expected a token for {source:?}"))
}

#[rstest::fixture]
pub fn tokens<'src>(
    #[default(IF_TRUE_PASS)] source: &'src str,
    #[default(TokenSelection::All)] selection: TokenSelection,
    #[with(source)] mut lexer: Lexer<'src>,
) -> TokensFixture<'src> {
    let _ = source;
    let mut tokens: Vec<_> = lexer.by_ref().collect();

    drop(lexer.take_errors());
    drop(lexer.take_warnings());

    if matches!(selection, TokenSelection::SourceOnly) {
        tokens.retain(|token| {
            !matches!(
                token.kind,
                TokenKind::Indent | TokenKind::Dedent | TokenKind::EndOfFile | TokenKind::Newline
            )
        });
    }

    TokensFixture { tokens }
}
