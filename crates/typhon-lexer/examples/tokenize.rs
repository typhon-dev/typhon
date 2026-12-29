//! Tokenize a typed module, including method names, comprehensions, and a context manager.

use std::io;

use io::Write;
use typhon_lexer::lexer::Lexer;
use typhon_lexer::token::TokenKind;
use typhon_macros::unused_deps;
use typhon_source::types::FileId;

unused_deps![logos, rstest, rustc_hash, thiserror];

const SOURCE: &str = r"class Example:
    def public(self: Example, value: int) -> int:
        return value + 1

    def _private(self: Example, value: int) -> int:
        return value - 1

    def __mangled(self: Example, value: int) -> int:
        return value * 2

def add(x: int, y: int) -> int:
    return x + y

def answer() -> int:
    return add(40, 2)

def resource_demo(items: list[int], manager: ResourceManager) -> Result:
    squares = [item * item for item in items]
    lookup = {item: item + 1 for item in items}

    with manager as handle:
        return handle.process(squares, lookup)
";

fn format_lexeme(lexeme: &str) -> String {
    if lexeme.is_empty() {
        return "∅".to_string();
    }

    lexeme.escape_debug().to_string()
}

fn main() -> io::Result<()> {
    let mut lexer = Lexer::new(SOURCE, FileId::new(0));
    let mut stdout = io::stdout().lock();

    writeln!(stdout, "Tokens:")?;

    for token in lexer.by_ref() {
        if token.kind == TokenKind::EndOfFile {
            break;
        }

        writeln!(
            stdout,
            "  {:<18} {:<12} {}..{}",
            token.kind.to_string(),
            format_lexeme(token.lexeme()),
            token.span().start,
            token.span().end
        )?;
    }

    let warnings = lexer.take_warnings();

    if !warnings.is_empty() {
        writeln!(stdout, "\nWarnings:")?;

        for warning in warnings {
            writeln!(stdout, "  {warning}")?;
        }
    }

    let errors = lexer.take_errors();

    if !errors.is_empty() {
        writeln!(stdout, "\nErrors:")?;

        for error in errors {
            writeln!(stdout, "  {error}")?;
        }
    }

    Ok(())
}
