# typhon-lexer

Lexer for the Typhon programming language.

This crate converts Typhon source code into a stream of tokens. It uses the
[`logos`](https://crates.io/crates/logos) crate for fast tokenization and adds Python-style
indentation handling on top: tracking `INDENT`/`DEDENT` tokens, implicit and explicit line
continuations, soft keywords, and tab/space warnings.

LF, CRLF and CR each count as one physical line ending. Newline tokens retain their original bytes,
including both bytes of CRLF. Comments stop before the line ending.

Adjacent string literals produce separate tokens. Each retains its original prefix, quotes, and byte
range so the parser can decode and combine compatible values. `Token::lexeme_unquote` removes the
prefix and delimiters without interpreting escapes.

Tabs advance to the next eight-column stop. Tab-only blocks are valid. Mixed prefixes warn unless
interpreting tabs as one column changes the block structure. That ambiguity and dedents to unknown
levels produce `LexError::InvalidSyntax` with the full indentation prefix as the span. Source
columns count bytes from one, not visual columns. After an invalid token, `Lexer::byte_offset()`
points just past its last byte even though `next()` returned `None`.

The lexer is intentionally free of any dependency on the parser's diagnostics module: diagnostics
are accumulated locally on the lexer and drained by the consumer (typically the parser) between
tokens. This keeps the dependency graph acyclic so the lexer can be reused by tools (LSP, formatter,
REPL) without pulling in the full parser.

## Architecture

The crate is organized into the following modules:

- **[`lexer`](src/lexer.rs)**: Core [`Lexer`](src/lexer.rs) implementation
  - Wraps a `logos::Lexer` and adds Python-style indentation tracking
  - Accumulates [`LexError`](src/error.rs) and [`LexWarning`](src/error.rs) values for consumer
    drain via `Lexer::take_errors` / `Lexer::take_warnings`
- **[`token`](src/token.rs)**: Token definitions
  - [`Token`](src/token.rs): A lexed token with span and lexeme
  - [`TokenKind`](src/token.rs): Logos-derived enum of all token variants
  - [`BracketType`](src/token.rs): Open/close bracket classification
- **[`rules`](src/rules.rs)**: Helper rules used by the lexer
  - Soft keyword recognition (`match`, `case`, `type`, `_`)
  - String literal classification and content extraction
  - Line continuation and template-string interpolation detection
- **[`error`](src/error.rs)**: Lexer diagnostic types
  - [`LexError`](src/error.rs) and [`LexErrorKind`](src/error.rs)
  - [`LexErrorBuilder`](src/error.rs) fluent constructor
  - [`LexWarning`](src/error.rs) for non-fatal lexer diagnostics

## Usage

```rust
use typhon_lexer::lexer::Lexer;
use typhon_lexer::token::TokenKind;
use typhon_source::types::FileId;

let mut lexer = Lexer::new("def greet(): ...", FileId::new(1));
let tokens: Vec<TokenKind> = (&mut lexer).map(|t| t.kind).collect();
let errors = lexer.take_errors();
let warnings = lexer.take_warnings();
```

Consumers convert [`LexError`](src/error.rs) / [`LexWarning`](src/error.rs) values to their own
diagnostic types via `From` impls (see `typhon-parser`'s `Diagnostic` for a reference
implementation).
