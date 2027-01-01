# Typhon

![Typhon programming language](docs/images/logo-hi-res.png)

Typhon is an experimental, statically typed programming language based on Python 3 syntax,
implemented in Rust with an LLVM backend. The project focuses on learning, compiler design, and a
small, testable native compiler before expanding the language or toolchain.

> [!WARNING] Typhon is not a production-ready Python replacement. Language design documents describe
> intended behavior, not a guarantee of implemented support.

## Current state

- Lexing, arena-backed AST construction, parsing, semantic analysis, MIR lowering, optimization
  infrastructure, and LLVM IR generation have implementations and tests. Their presence does not
  mean every accepted language construct is correctly compiled.
- `typhon check`, `typhon build` and the
  [single-file compiler `tyc`](crates/typhon-compiler/README.md#direct-compiler) share parsing and
  semantic analysis. [Standalone builds](crates/typhon/README.md#build-inputs-and-output) currently
  link a zero-argument `main` returning `int` or `None`. They support integer and boolean locals,
  integer comparisons and `if`/`elif`/`else`. Addition, subtraction and negation require proof that
  each executed result fits in signed 64-bit storage. Use `--emit-llvm` to inspect module IR
  instead.
- `typhon run` does not execute Typhon programs yet. Unimplemented subcommands return a nonzero
  status rather than reporting success.
- Runtime ABI integration, executable linking, the supported language subset, and end-to-end
  acceptance tests are incomplete.
- REPL, LSP, standard-library, and other tool implementations are incomplete. Python-package
  compatibility, performance improvements, and broad Python equivalence are not established.

See [ROADMAP.md](ROADMAP.md) for milestones and known limitations.

## Explore the Project

- [Current CLI commands](crates/typhon/README.md) and [proposed CLI specification](docs/cli/SPEC.md)
- [Contributor setup and commands](CONTRIBUTING.md)
- [Documentation index](docs/README.md)
- [Compiler architecture and boundaries](docs/architecture/README.md)
- [Language grammar](docs/language/GRAMMAR.md) and [specification](docs/language/SPECIFICATION.md)
- [Language decision records](docs/tldr/README.md)

## Build and Inspect

Install the repository-pinned Rust toolchain and LLVM 23.1 dependencies described in
[contributor setup](CONTRIBUTING.md#development-setup). Run commands from the workspace root:

```shell
git clone https://github.com/typhon-dev/typhon.git
cd typhon
cargo build --workspace
cargo test --workspace
cargo run --package typhon -- --help
```

To inspect an example's parsed AST without executing it:

```shell
cargo run --package typhon-parser --example parse_module -- examples/hello.ty
```

Rust formatting uses pinned nightly rustfmt followed by [tydi](tools/tydi/README.md). Builds, tests,
Clippy, and tydi use stable Rust. See [development commands](CONTRIBUTING.md#development-commands)
for formatting, lint, documentation, and configuration checks.

With [Just](https://just.systems/) installed, run `just` to list optional developer workflows. See
[Just shortcuts](CONTRIBUTING.md#optional-just-workflows) for targeted commands and checks.

## Components

The [compiler-stage ownership document](docs/architecture/compiler-stage-boundaries.md) explains
boundaries; crate READMEs provide local context.

| Area                | Packages                                                                                                                                           |
| ------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------- |
| Source and frontend | [typhon-source](crates/typhon-source), [typhon-lexer](crates/typhon-lexer), [typhon-ast](crates/typhon-ast), [typhon-parser](crates/typhon-parser) |
| Semantic analysis   | [typhon-analyzer](crates/typhon-analyzer)                                                                                                          |
| Middle-end          | [typhon-mir](crates/typhon-mir), [typhon-mir-builder](crates/typhon-mir-builder), [typhon-mir-optimizer](crates/typhon-mir-optimizer)              |
| Backend             | [typhon-codegen-llvm](crates/typhon-codegen-llvm)                                                                                                  |
| Runtime and library | [typhon-runtime](crates/typhon-runtime), [typhon-stdlib](crates/typhon-stdlib)                                                                     |
| Tools               | [typhon](crates/typhon), [typhon-repl](crates/typhon-repl), [typhon-lsp](crates/typhon-lsp)                                                        |
| Developer tooling   | [tydi](tools/tydi)                                                                                                                                 |
| Shared macros       | [typhon-macros](crates/typhon-macros)                                                                                                              |

## Contributing

Contributions are welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md), use GitHub issues for bugs
and feature discussions, and keep compiler behavior changes accompanied by focused tests and honest
status documentation. Coding agents start with [AGENTS.md](AGENTS.md).

## License

Typhon is licensed under [Apache-2.0](LICENSE).
