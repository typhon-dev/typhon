# typhon-parser

Parser for the Typhon programming language.

This crate converts Typhon token streams into arena-backed abstract syntax trees. It owns the parser
state machine, syntax diagnostics, parser helper functions, and the typed `Parse` trait used by
syntax productions.

## Architecture

The crate is organized into the following modules:

- **[`parser`](src/parser.rs)**: Core [`Parser`](src/parser.rs) implementation and typed parse API
  - [`Parser`](src/parser/core.rs): wraps the lexer, AST arena, lookahead buffer, diagnostics, and
    parser state
  - [`Parse`](src/parser/core.rs): production trait implemented by AST node types
  - [`parser/declarations`](src/parser/declarations.rs): function, class, and type declarations
  - [`parser/expressions`](src/parser/expressions.rs): Pratt expression parsing and expression
    helpers
  - [`parser/statements`](src/parser/statements.rs): statement dispatch and statement productions
  - [`parser/modules`](src/parser/modules.rs): module and import parsing
  - [`parser/patterns`](src/parser/patterns.rs): match statement pattern parsing
- **[`diagnostics`](src/diagnostics.rs)**: Parser diagnostic types and reporting utilities
  - [`ParseError`](src/diagnostics/error.rs): parser error type
  - [`DiagnosticReporter`](src/diagnostics/reporter.rs): diagnostic accumulator and formatter
- **[`helpers`](src/helpers.rs)**: Shared parser helper functions

## Usage

```rust
use std::sync::Arc;

use typhon_ast::nodes::Module;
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

Grammar productions implement [`Parse`](src/parser/core.rs), allowing call sites to request a syntax
production by AST node type:

```rust
use typhon_ast::nodes::{ExpressionStmt, Module};
use typhon_parser::parser::Parser;

let module = parser.parse::<Module>().expect("module should parse");
let statement = parser.parse::<ExpressionStmt>().expect("statement should parse");
```

Expression parsing remains Pratt-based internally so precedence and associativity stay centralized
in [`parser/expressions`](src/parser/expressions.rs).

## Local Invariants

This crate owns Typhon parsing and parser diagnostics.

- Mirror `typhon-ast` node-family structure for parser modules
- Do not add parser catch-all modules when a node-family module exists
- Keep parser details out of analyzer, runtime, CLI, and LSP crates except through public parser
  APIs
- Keep diagnostic helpers in diagnostics-focused modules and preserve source-span accuracy
- Preserve parser/AST round-trip semantics for formatter-facing behavior
- Prefer the typed `Parse` trait direction over broad inherent `parse_*` methods
- Use parser methods as focused helpers when behavior is shared across node parsers
- Keep grammar-production implementations close to the AST node family they parse
- Update call sites rather than adding compatibility shims unless a transition plan requires one

See [AST node-family mirroring](../../docs/architecture/ast-node-family-mirroring.md).

## Parser Test Fixtures

Parser fixture providers and static Typhon source fixtures live under
[`tests/fixtures/`](tests/fixtures/). Follow the local
[parser fixture governance](tests/fixtures/README.md) before adding parser fixtures, serialized
parser fixture families, parser snapshots, or generated-failure regressions.

Parser Typhon source inputs should usually be static `*.ty` files read by parser fixture providers
or test cases. Inline Typhon snippets in Rust tests are reserved for trivial token-level or
expression-level cases. Existing parser tests may be removed and rewritten when a clean replacement
better matches the accepted parser testing strategy.

## Diagnostics

The parser forwards lexer errors and warnings into parser-level diagnostics. Consumers can inspect
those diagnostics after parsing:

```rust
for diagnostic in parser.diagnostics().diagnostics() {
    eprintln!("{}", diagnostic.message);
}
```
