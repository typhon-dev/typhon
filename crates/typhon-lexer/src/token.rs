//! Token definitions for the Typhon programming language.
//!
//! This module defines the token types and structures used by the lexer.

use std::{fmt, ops};

use logos::Logos;

/// Represents a bracket type for tracking open/close brackets
/// Used for implicit line continuation
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BracketType {
    /// Closing bracket: `)`, `]`, or `}`
    Close,
    /// Opening bracket: `(`, `[`, or `{`
    Open,
}

/// Represents the type of token in the Typhon language.
///
/// This enum contains all token types recognized by the lexer, including:
///
/// - Keywords like `if`, `else`, `def`
/// - Literals like strings, numbers
/// - Operators and delimiters
/// - Special tokens for Python-style indentation
#[derive(Logos, Debug, Eq, PartialEq, Clone, Copy, Hash)]
#[expect(
    clippy::arbitrary_source_item_ordering,
    reason = "token variants are grouped by lexical category to keep lexer definitions readable and aligned with display handling"
)]
#[logos(skip r"[ \t\f]+")] // Skip regular whitespace but not newlines
pub enum TokenKind {
    // Keywords
    #[token("and")]
    And,
    #[token("as")]
    As,
    #[token("assert")]
    Assert,
    #[token("async")]
    Async,
    #[token("await")]
    Await,
    #[token("break")]
    Break,
    #[token("class")]
    Class,
    #[token("continue")]
    Continue,
    #[token("def")]
    Def,
    #[token("del")]
    Del,
    #[token("elif")]
    Elif,
    #[token("else")]
    Else,
    #[token("except")]
    Except,
    #[token("finally")]
    Finally,
    #[token("for")]
    For,
    #[token("from")]
    From,
    #[token("global")]
    Global,
    #[token("if")]
    If,
    #[token("import")]
    Import,
    #[token("in")]
    In,
    #[token("is")]
    Is,
    #[token("lambda")]
    Lambda,
    #[token("nonlocal")]
    Nonlocal,
    #[token("not")]
    Not,
    #[token("or")]
    Or,
    #[token("pass")]
    Pass,
    #[token("raise")]
    Raise,
    #[token("return")]
    Return,
    #[token("try")]
    Try,
    #[token("while")]
    While,
    #[token("with")]
    With,
    #[token("yield")]
    Yield,

    // Keyword literals
    #[token("True")]
    True,
    #[token("False")]
    False,
    #[token("None")]
    None,

    // Type system tokens
    #[token("->")]
    Arrow,
    #[token("...")]
    Ellipsis,

    // Walrus operator (assignment expression)
    #[token(":=")]
    ColonEqual,

    // Pattern matching
    #[token("!")]
    Exclamation,

    // Literals
    #[regex(r"[0-9][0-9_]*")]
    IntLiteral,
    #[regex(r"0[xX][0-9a-fA-F][0-9a-fA-F_]*")]
    HexLiteral,
    #[regex(r"0[bB][01][01_]*")]
    BinLiteral,
    #[regex(r"0[oO][0-7][0-7_]*")]
    OctLiteral,
    #[regex(r"[0-9][0-9_]*\.[0-9][0-9_]*([eE][+-]?[0-9][0-9_]*)?")]
    FloatLiteral,
    #[regex(r"[0-9]+j")]
    ImaginaryLiteral,

    #[regex(r#""([^\\"]|\\.)*""#)]
    #[regex(r#"'([^\\']|\\.)*'"#)]
    StringLiteral,

    #[regex(r#""{3}[^"]*"{3}"#)]
    #[regex(r#"'{3}[^']*'{3}"#)]
    MultilineStringLiteral,

    // Properly handle format strings, allowing for raw format strings
    #[regex(r#"f"([^\\"]|\\.)*""#, ignore(case))]
    #[regex(r#"f'([^\\']|\\.)*'"#, ignore(case))]
    #[regex(r#"(rf|fr)"([^"])*""#, ignore(case))]
    #[regex(r#"(rf|fr)'([^'])*'"#, ignore(case))]
    FmtStringLiteral,

    // Properly handle template strings, allowing for raw template strings
    #[regex(r#"t"([^\\"]|\\.)*""#, ignore(case))]
    #[regex(r#"t'([^\\']|\\.)*'"#, ignore(case))]
    #[regex(r#"(rt|tr)"([^"])*""#, ignore(case))]
    #[regex(r#"(rt|tr)'([^'])*'"#, ignore(case))]
    TmplStringLiteral,

    // Multiline format strings - allow quotes as long as not 3 in a row
    #[regex(r#"f"{3}(([^"]|"[^"]|""[^"])*)"{3}"#, ignore(case))]
    #[regex(r#"f'{3}(([^']|'[^']|''[^'])*)'{3}"#, ignore(case))]
    #[regex(r#"(rf|fr)"{3}(([^"]|"[^"]|""[^"])*)"{3}"#, ignore(case))]
    #[regex(r#"(rf|fr)'{3}(([^']|'[^']|''[^'])*)'{3}"#, ignore(case))]
    MultilineFmtStringLiteral,

    // Multiline template strings - allow quotes as long as not 3 in a row
    #[regex(r#"t"{3}(([^"]|"[^"]|""[^"])*)"{3}"#, ignore(case))]
    #[regex(r#"t'{3}(([^']|'[^']|''[^'])*)'{3}"#, ignore(case))]
    #[regex(r#"(rt|tr)"{3}(([^"]|"[^"]|""[^"])*)"{3}"#, ignore(case))]
    #[regex(r#"(rt|tr)'{3}(([^']|'[^']|''[^'])*)'{3}"#, ignore(case))]
    MultilineTmplStringLiteral,

    // Raw string literals
    #[regex(r#"r"([^"])*""#, ignore(case))]
    #[regex(r#"r'([^'])*'"#, ignore(case))]
    RawStringLiteral,

    // Bytes literals, with and without raw prefix
    #[regex(r#"b"([^\\"]|\\.)*""#, ignore(case))]
    #[regex(r#"b'([^\\']|\\.)*'"#, ignore(case))]
    #[regex(r#"(rb|br)"([^"])*""#, ignore(case))]
    #[regex(r#"(rb|br)'([^'])*'"#, ignore(case))]
    BytesLiteral,

    // Multiline bytes literals - allow quotes as long as not 3 in a row
    #[regex(r#"b"{3}(([^"]|"[^"]|""[^"])*)"{3}"#, ignore(case))]
    #[regex(r#"b'{3}(([^']|'[^']|''[^'])*)'{3}"#, ignore(case))]
    #[regex(r#"(rb|br)"{3}(([^"]|"[^"]|""[^"])*)"{3}"#, ignore(case))]
    #[regex(r#"(rb|br)'{3}(([^']|'[^']|''[^'])*)'{3}"#, ignore(case))]
    MultilineBytesLiteral,

    // Identifiers - single unified token type
    // Naming convention semantics (private, const, mangled, dunder)
    // are determined by the AST layer
    #[regex(r"_*[a-zA-Z][a-zA-Z0-9_]*")]
    Identifier,

    // Operators
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("//")]
    DoubleSlash,
    #[token("%")]
    Percent,
    #[token("**")]
    DoubleStar,
    #[token("<<")]
    LeftShift,
    #[token(">>")]
    RightShift,
    #[token("&")]
    Ampersand,
    #[token("|")]
    Pipe,
    #[token("^")]
    Caret,
    #[token("~")]
    Tilde,
    #[token("@")]
    At,

    // Comparisons
    #[token("<")]
    LessThan,
    #[token(">")]
    GreaterThan,
    #[token("<=")]
    LessEqual,
    #[token(">=")]
    GreaterEqual,
    #[token("==")]
    Equal,
    #[token("!=")]
    NotEqual,

    // Assignments
    #[token("=")]
    Assign,
    #[token("+=")]
    PlusEqual,
    #[token("-=")]
    MinusEqual,
    #[token("*=")]
    StarEqual,
    #[token("/=")]
    SlashEqual,
    #[token("//=")]
    DoubleSlashEqual,
    #[token("%=")]
    PercentEqual,
    #[token("**=")]
    DoubleStarEqual,
    #[token("<<=")]
    LeftShiftEqual,
    #[token(">>=")]
    RightShiftEqual,
    #[token("&=")]
    AmpersandEqual,
    #[token("|=")]
    PipeEqual,
    #[token("^=")]
    CaretEqual,
    #[token("@=")]
    AtEqual,

    // Delimiters
    #[token("(")]
    LeftParen,
    #[token(")")]
    RightParen,
    #[token("[")]
    LeftBracket,
    #[token("]")]
    RightBracket,
    #[token("{")]
    LeftBrace,
    #[token("}")]
    RightBrace,
    #[token(",")]
    Comma,
    #[token(":")]
    Colon,
    #[token(".")]
    Dot,
    #[token(";")]
    Semicolon,

    // Whitespace and comments
    #[regex(r"\n")]
    Newline,
    #[regex(r"#[^\n]*", logos::skip)]
    Comment,

    // Synthetic tokens
    Indent,
    Dedent,
    EndOfFile,

    // Pattern matching and soft keywords (only act as keywords in specific contexts)
    #[token("match")]
    Match,
    #[token("case")]
    Case,
    #[token("type")]
    Type,
    #[token("_")]
    Underscore,

    SoftKeyword,

    // Error
    Error,
}

impl fmt::Display for TokenKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            // Keywords
            Self::And => write!(formatter, "and"),
            Self::As => write!(formatter, "as"),
            Self::Assert => write!(formatter, "assert"),
            Self::Async => write!(formatter, "async"),
            Self::Await => write!(formatter, "await"),
            Self::Break => write!(formatter, "break"),
            Self::Class => write!(formatter, "class"),
            Self::Continue => write!(formatter, "continue"),
            Self::Def => write!(formatter, "def"),
            Self::Del => write!(formatter, "del"),
            Self::Elif => write!(formatter, "elif"),
            Self::Else => write!(formatter, "else"),
            Self::Except => write!(formatter, "except"),
            Self::Finally => write!(formatter, "finally"),
            Self::For => write!(formatter, "for"),
            Self::From => write!(formatter, "from"),
            Self::Global => write!(formatter, "global"),
            Self::If => write!(formatter, "if"),
            Self::Import => write!(formatter, "import"),
            Self::In => write!(formatter, "in"),
            Self::Is => write!(formatter, "is"),
            Self::Lambda => write!(formatter, "lambda"),
            Self::Nonlocal => write!(formatter, "nonlocal"),
            Self::Not => write!(formatter, "not"),
            Self::Or => write!(formatter, "or"),
            Self::Pass => write!(formatter, "pass"),
            Self::Raise => write!(formatter, "raise"),
            Self::Return => write!(formatter, "return"),
            Self::Try => write!(formatter, "try"),
            Self::While => write!(formatter, "while"),
            Self::With => write!(formatter, "with"),
            Self::Yield => write!(formatter, "yield"),

            // Keyword literals
            Self::True => write!(formatter, "True"),
            Self::False => write!(formatter, "False"),
            Self::None => write!(formatter, "None"),

            // Type system tokens
            Self::Arrow => write!(formatter, "->"),
            Self::Ellipsis => write!(formatter, "..."),
            Self::ColonEqual => write!(formatter, ":="),
            Self::Exclamation => write!(formatter, "!"),

            // Literals
            Self::IntLiteral => write!(formatter, "<int>"),
            Self::HexLiteral => write!(formatter, "<hex>"),
            Self::BinLiteral => write!(formatter, "<bin>"),
            Self::OctLiteral => write!(formatter, "<oct>"),
            Self::FloatLiteral => write!(formatter, "<float>"),
            Self::ImaginaryLiteral => write!(formatter, "<imaginary>"),
            Self::StringLiteral => write!(formatter, "<string>"),
            Self::FmtStringLiteral => write!(formatter, "<format string>"),
            Self::TmplStringLiteral => write!(formatter, "<template string>"),
            Self::RawStringLiteral => write!(formatter, "<raw string>"),
            Self::BytesLiteral => write!(formatter, "<bytes>"),
            Self::MultilineStringLiteral => write!(formatter, "<multiline string>"),
            Self::MultilineFmtStringLiteral => write!(formatter, "<multiline format string>"),
            Self::MultilineTmplStringLiteral => write!(formatter, "<multiline template string>"),
            Self::MultilineBytesLiteral => write!(formatter, "<multiline bytes>"),

            // Identifiers
            Self::Identifier => write!(formatter, "<identifier>"),

            // Operators
            Self::Plus => write!(formatter, "+"),
            Self::Minus => write!(formatter, "-"),
            Self::Star => write!(formatter, "*"),
            Self::Slash => write!(formatter, "/"),
            Self::DoubleSlash => write!(formatter, "//"),
            Self::Percent => write!(formatter, "%"),
            Self::DoubleStar => write!(formatter, "**"),
            Self::LeftShift => write!(formatter, "<<"),
            Self::RightShift => write!(formatter, ">>"),
            Self::Ampersand => write!(formatter, "&"),
            Self::Pipe => write!(formatter, "|"),
            Self::Caret => write!(formatter, "^"),
            Self::Tilde => write!(formatter, "~"),
            Self::At => write!(formatter, "@"),

            // Comparisons
            Self::LessThan => write!(formatter, "<"),
            Self::GreaterThan => write!(formatter, ">"),
            Self::LessEqual => write!(formatter, "<="),
            Self::GreaterEqual => write!(formatter, ">="),
            Self::Equal => write!(formatter, "=="),
            Self::NotEqual => write!(formatter, "!="),

            // Assignments
            Self::Assign => write!(formatter, "="),
            Self::PlusEqual => write!(formatter, "+="),
            Self::MinusEqual => write!(formatter, "-="),
            Self::StarEqual => write!(formatter, "*="),
            Self::SlashEqual => write!(formatter, "/="),
            Self::DoubleSlashEqual => write!(formatter, "//="),
            Self::PercentEqual => write!(formatter, "%="),
            Self::DoubleStarEqual => write!(formatter, "**="),
            Self::LeftShiftEqual => write!(formatter, "<<="),
            Self::RightShiftEqual => write!(formatter, ">>="),
            Self::AmpersandEqual => write!(formatter, "&="),
            Self::PipeEqual => write!(formatter, "|="),
            Self::CaretEqual => write!(formatter, "^="),
            Self::AtEqual => write!(formatter, "@="),

            // Delimiters
            Self::LeftParen => write!(formatter, "("),
            Self::RightParen => write!(formatter, ")"),
            Self::LeftBracket => write!(formatter, "["),
            Self::RightBracket => write!(formatter, "]"),
            Self::LeftBrace => write!(formatter, "{{"),
            Self::RightBrace => write!(formatter, "}}"),
            Self::Comma => write!(formatter, ","),
            Self::Colon => write!(formatter, ":"),
            Self::Dot => write!(formatter, "."),
            Self::Semicolon => write!(formatter, ";"),

            // Whitespace and comments
            Self::Newline => write!(formatter, "<newline>"),
            Self::Comment => write!(formatter, "<comment>"),

            // Synthetic tokens
            Self::Indent => write!(formatter, "<indent>"),
            Self::Dedent => write!(formatter, "<dedent>"),
            Self::EndOfFile => write!(formatter, "<end of file>"),
            Self::Match => write!(formatter, "match"),
            Self::Case => write!(formatter, "case"),
            Self::Type => write!(formatter, "type"),
            Self::Underscore => write!(formatter, "_"),
            Self::SoftKeyword => write!(formatter, "<soft keyword>"),

            // Error
            Self::Error => write!(formatter, "<error>"),
        }
    }
}

/// Represents a token in the Typhon language.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Token<'src> {
    /// The kind of token.
    pub kind: TokenKind,
    /// The lexeme (the actual text of the token) from the source code.
    pub lexeme: &'src str,
    /// The span of the token in the source code.
    pub span: ops::Range<usize>,
}

impl<'src> Token<'src> {
    /// Creates a new token.
    #[must_use]
    pub const fn new(kind: TokenKind, lexeme: &'src str, span: ops::Range<usize>) -> Self {
        Self { kind, lexeme, span }
    }

    /// Creates a token with an empty lexeme.
    #[must_use]
    pub const fn with_empty_lexeme(kind: TokenKind, span: ops::Range<usize>) -> Self {
        Self { kind, span, lexeme: "" }
    }

    /// Returns the token kind.
    #[must_use]
    pub const fn kind(&self) -> &TokenKind {
        &self.kind
    }

    /// Returns the lexeme.
    #[must_use]
    pub const fn lexeme(&self) -> &'src str {
        self.lexeme
    }

    /// Returns the span.
    #[must_use]
    pub const fn span(&self) -> &ops::Range<usize> {
        &self.span
    }

    /// Get the lexeme of the string literals token without surrounding quotes
    #[must_use]
    pub fn lexeme_unquote(&self) -> &str {
        let (mut start, end) = match self.kind {
            TokenKind::StringLiteral => (1, self.lexeme.len() - 1),
            TokenKind::MultilineStringLiteral => (3, self.lexeme.len() - 3),

            TokenKind::RawStringLiteral
            | TokenKind::BytesLiteral
            | TokenKind::FmtStringLiteral
            | TokenKind::TmplStringLiteral => (2, self.lexeme.len() - 1),

            TokenKind::MultilineFmtStringLiteral
            | TokenKind::MultilineBytesLiteral
            | TokenKind::MultilineTmplStringLiteral => (4, self.lexeme.len() - 3),

            _ => (0, self.lexeme.len()),
        };

        // Slice an extra character from lexeme start if contains multiple
        // string modifiers (e.g. `rf"raw format string: {value}"`)
        if [
            TokenKind::BytesLiteral,
            TokenKind::FmtStringLiteral,
            TokenKind::MultilineBytesLiteral,
            TokenKind::MultilineFmtStringLiteral,
            TokenKind::MultilineTmplStringLiteral,
            TokenKind::RawStringLiteral,
            TokenKind::TmplStringLiteral,
        ]
        .contains(&self.kind)
            && self.kind.to_string().get(..2).is_some_and(|prefix| {
                prefix.eq_ignore_ascii_case("rf")
                    || prefix.eq_ignore_ascii_case("fr")
                    || prefix.eq_ignore_ascii_case("rt")
                    || prefix.eq_ignore_ascii_case("tr")
            })
        {
            start += 1;
        }

        &self.lexeme[start..end]
    }

    /// Checks if the token is of the specified kind.
    #[must_use]
    pub fn is(&self, kind: TokenKind) -> bool {
        self.kind == kind
    }
}

impl fmt::Display for Token<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} at {}..{}", self.kind, self.span.start, self.span.end)
    }
}
