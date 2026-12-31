# typhon-parser

Parser for the Typhon programming language.

This crate converts Typhon token streams into arena-backed abstract syntax trees. It owns the parser
state machine, syntax diagnostics, parser helper functions, and the typed `Parse` trait used by
syntax productions.

## Usage

```rust
use std::sync::Arc;

use typhon_ast::modules::Module;
use typhon_parser::parser::Parser;
use typhon_source::types::SourceManager;

let source = "def greet(name: str) -> str:\n    return name\n";
let mut source_manager = SourceManager::new();
let file_id = source_manager.add_file("example.ty".to_string(), source.to_string());
let source_manager = Arc::new(source_manager);
let mut parser = Parser::new(source, file_id, source_manager);
let module_id = parser.parse::<Module>().expect("module should parse");
let ast = parser.ast();
```

## Parse trait

Grammar productions implement [`Parse`](src/parser/core.rs), allowing call sites to select a
production by AST node type, such as `parser.parse::<Module>()`.

Expression parsing remains Pratt-based internally so precedence and associativity stay centralized
in the private [`expressions`](src/expressions.rs) family. Syntax families live alongside the
[`parser`](src/parser.rs) API rather than inside it. The [`context`](src/context.rs) module exposes
parser context, flags, and syntax categories.

## Statement boundaries

Simple statements on the same logical line require a semicolon. A trailing semicolon is allowed, but
a compound statement must start a new logical line. Each indented suite consumes its own dedent.
Annotations stop at a logical newline; line breaks inside delimiters still allow continuation.

An invalid token stops module parsing with a located error, even when encountered during lookahead.
Numeric spellings such as `0x_FF`, `2e3`, `1.5J` and `1e2j` are currently diagnosed as unsupported
rather than interpreted as two statements.

## Assignments

`x: int` is a `VariableDecl`, while `obj.x = 1` is an `AssignmentStmt`. An annotation on an
attribute, subscription or parenthesized name produces an `AnnotatedAssignmentStmt`. Its children
are the target, the type annotation and, only when present, the initializer. The analyzer determines
whether a write is valid for the target type.

## Calls and subscripts

`CallExpr::args` holds positional values and `*items`; `CallExpr::keywords` holds named arguments
and `**options`. Both expansions use `StarredExpr`. The containing list distinguishes their meaning,
and source spans preserve their positions when the two groups interleave. A sole generator can use
the call's parentheses, as in `sum(value for value in values)`.

Each subscript dimension can be an index, a slice or a starred index. A comma or a lone starred
index creates a tuple, so `data[*indices]` and `data[indices]` have different trees.

## Literal values

The parser keeps the source spelling in `LiteralExpr::raw_value` and stores the decoded value
separately. For example, `b"\xff"` contains one byte, while `rb"\xff"` contains four. Adjacent
ordinary strings or adjacent bytes literals on the same logical line form one value. Mixing bytes
and text is an error. Joining formatted or template strings is not yet supported.

Malformed hexadecimal and Unicode escapes produce errors at the escape. Unrecognized escapes retain
their backslash and produce a warning. Named Unicode escapes and surrogate code points are not
supported. Parsing a bytes literal does not imply native code generation for bytes.

## Interpolated strings

The [string parser](src/expressions/strings.rs) parses each field in an f-string or template string
as one complete expression. Field nodes share the surrounding module's arena and symbol interner.
Their spans refer to the original file, including for fields nested inside other strings.

Doubled braces in literal text represent single braces. The current AST cannot retain conversions or
format specifications, so the parser reports them rather than dropping part of a field.

## Parser Test Fixtures

Parser fixture providers and static Typhon source fixtures live under
[`tests/fixtures/`](tests/fixtures/). Follow the local
[parser fixture governance](tests/fixtures/README.md) before adding parser fixtures, serialized
parser fixture families, parser snapshots, or generated-failure regressions.

Tests use static Typhon source fixtures, direct assertions, and reviewed text snapshots of AST
outlines and diagnostics.

## Diagnostics

The parser forwards lexer errors and warnings into parser-level diagnostics. Consumers can inspect
those diagnostics after parsing:

```rust
for diagnostic in parser.diagnostics().diagnostics() {
    eprintln!("{}", diagnostic.message);
}
```
