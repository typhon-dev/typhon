//! Decode literal segments without shifting source offsets or reinterpreting escaped characters.

use std::str::Chars;

use typhon_lexer::token::{Token, TokenKind};

use crate::diagnostics::{ParseError, ParseResult};
use crate::parser::Parser;

pub(super) enum Output<'value> {
    Bytes(&'value mut Vec<u8>),
    Text(&'value mut String),
}

impl Output<'_> {
    fn push(&mut self, character: char) {
        match self {
            Self::Bytes(bytes) => bytes.push(u8::try_from(character).expect("validated byte")),
            Self::Text(text) => text.push(character),
        }
    }
}

/// One token may contain multiple literal fragments separated by interpolation fields.
pub(super) struct LiteralBody<'src> {
    multiline: bool,
    pub(super) raw: bool,
    pub(super) start: usize,
    pub(super) text: &'src str,
}

impl<'src> LiteralBody<'src> {
    pub(super) fn new(token: &Token<'src>) -> Self {
        let text = token.lexeme_unquote();
        let multiline = matches!(
            token.kind,
            TokenKind::MultilineStringLiteral
                | TokenKind::MultilineBytesLiteral
                | TokenKind::MultilineFmtStringLiteral
                | TokenKind::MultilineTmplStringLiteral
        );
        let quotes = if multiline { 3 } else { 1 };
        let start = token.span.end - quotes - text.len();
        let prefix = &token.lexeme[..start - token.span.start - quotes];

        Self { text, start, raw: prefix.contains(['r', 'R']), multiline }
    }

    pub(super) fn decode(
        &self,
        parser: &mut Parser<'_>,
        fragment: &str,
        offset: usize,
        mut output: Output<'_>,
    ) -> ParseResult<()> {
        let base = self.start + offset;
        let end = base + fragment.len();
        let mut chars = fragment.chars();

        if matches!(output, Output::Bytes(_))
            && let Some((index, character)) = fragment.char_indices().find(|(_, ch)| !ch.is_ascii())
        {
            let start = base + index;

            return Err(ParseError::invalid_literal(
                "bytes literals require ASCII source characters",
                parser.create_source_span(start, start + character.len_utf8()),
            ));
        }

        while let Some(character) = chars.next() {
            let start = end - chars.as_str().len() - character.len_utf8();

            match character {
                '\r' | '\n' if !self.multiline => {
                    consume_lf(character, &mut chars);

                    return Err(ParseError::invalid_literal(
                        "unescaped newline in short string",
                        parser.create_source_span(start, end - chars.as_str().len()),
                    ));
                }
                '\r' | '\n' => {
                    consume_lf(character, &mut chars);
                    output.push('\n');
                }
                '\\' => self.decode_escape(parser, &mut chars, start, &mut output)?,
                _ => output.push(character),
            }
        }

        Ok(())
    }

    fn decode_escape(
        &self,
        parser: &mut Parser<'_>,
        chars: &mut Chars<'_>,
        start: usize,
        output: &mut Output<'_>,
    ) -> ParseResult<()> {
        let Some(marker) = chars.next() else {
            // A backslash immediately before a field does not escape its opening brace.
            output.push('\\');

            return Ok(());
        };

        if matches!(marker, '\r' | '\n') {
            consume_lf(marker, chars);

            if self.raw {
                output.push('\\');
                output.push('\n');
            }

            return Ok(());
        }

        if self.raw {
            output.push('\\');
            output.push(marker);

            return Ok(());
        }

        let text = matches!(output, Output::Text(_));
        let decoded = match marker {
            '\\' | '\'' | '"' => marker,
            'a' => '\x07',
            'b' => '\x08',
            'f' => '\x0c',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'v' => '\x0b',
            '0'..='7' => octal_escape(parser, chars, start, marker, text),
            'x' => hex_escape(parser, chars, start, 2)?,
            'u' if text => hex_escape(parser, chars, start, 4)?,
            'U' if text => hex_escape(parser, chars, start, 8)?,
            'N' if text => {
                return Err(ParseError::invalid_literal(
                    "named Unicode escapes are not supported yet",
                    parser.create_source_span(start, start + 2),
                ));
            }
            _ => {
                parser.warn_escape(
                    "Unrecognized escape sequence",
                    start,
                    start + 1 + marker.len_utf8(),
                );
                output.push('\\');

                marker
            }
        };

        output.push(decoded);

        Ok(())
    }
}

fn consume_lf(character: char, chars: &mut Chars<'_>) {
    if character == '\r' && chars.as_str().starts_with('\n') {
        let _ = chars.next();
    }
}

fn hex_escape(
    parser: &Parser<'_>,
    chars: &mut Chars<'_>,
    start: usize,
    width: usize,
) -> ParseResult<char> {
    let mut value = 0;
    let end = start + 2 + chars.as_str().len();

    for _ in 0..width {
        let Some(digit) = chars.next().and_then(|c| c.to_digit(16)) else {
            return Err(ParseError::invalid_literal(
                format!("expected {width} hexadecimal digits in escape"),
                parser.create_source_span(start, end - chars.as_str().len()),
            ));
        };

        value = value * 16 + digit;
    }

    char::from_u32(value).ok_or_else(|| {
        ParseError::invalid_literal(
            "escape does not represent a Unicode scalar value",
            parser.create_source_span(start, start + 2 + width),
        )
    })
}

fn octal_escape(
    parser: &mut Parser<'_>,
    chars: &mut Chars<'_>,
    start: usize,
    first: char,
    text: bool,
) -> char {
    let mut value = u32::from(first) - u32::from('0');

    for _ in 0..2 {
        let Some(digit) = chars.clone().next().and_then(|c| c.to_digit(8)) else { break };
        let _ = chars.next();

        value = value * 8 + digit;
    }

    if value > 0o377 {
        parser.warn_escape("Octal escape exceeds 0o377", start, start + 4);

        // Python keeps the full code point in text, but only the low byte in bytes.
        if !text {
            value &= 0o377;
        }
    }

    char::from_u32(value).expect("three octal digits fit a Unicode scalar")
}
