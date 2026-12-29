# typhon-lsp

Language Server Protocol (LSP) implementation for the Typhon programming language.

This crate provides IDE features like autocomplete, go-to-definition, and diagnostics through the
Language Server Protocol.

## Local Invariants

This crate owns Language Server Protocol integration for Typhon.

- Reuse parser and analyzer infrastructure instead of duplicating language semantics
- Keep document management, diagnostics, capabilities, handlers, and server wiring separated
- Preserve incremental analysis assumptions and avoid global mutable language state
- Do not introduce LLVM or runtime implementation details into LSP behavior
- Keep diagnostics stable and source-span accurate
- LSP features must reflect language behavior from parser, analyzer, and language documentation

See [compiler stage boundaries](../../docs/architecture/compiler-stage-boundaries.md).

## Library API

Construct the server through `typhon_lsp::server::TyphonLanguageServer`. The binary uses this same
library implementation to serve the LSP connection over standard input and standard output; logging
remains separate from the protocol stream.
