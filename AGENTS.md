# AGENTS.md

Typhon is a statically typed programming language based on Python 3, implemented in Rust with LLVM
as its backend.

## Quick Reference

- **Package Manager:** Cargo
- **Build:** `cargo build --workspace`
- **Run CLI:** `cargo run --package typhon-cli --bin typhon -- --help`
- **Run REPL:** `cargo run --package typhon-cli --bin typhon`
- **Typecheck:** `cargo check --workspace`
- **Test:** `cargo test --workspace`
- **Rust Format Check:** `cargo +nightly-2026-12-08 fmt --all -- --check`
- **Rust Lint:** `cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings`

Run Cargo commands from the workspace root; use `--package <crate>` for targeted checks. Builds use
stable Rust and LLVM 18.1; nightly is needed only for configured unstable rustfmt options. Strict
workspace lint debt remains; do not describe the lint command as a passing full gate. See
[`CONTRIBUTING.md`](CONTRIBUTING.md#development-commands) for non-Rust checks.

## Response Format

- Every response MUST begin with one sentence stating the immediate next action or the result just
  achieved. This applies even to tool-only turns and short responses
- If a user message contradicts or corrects a prior plan, the next response MUST acknowledge that
  correction in its first sentence before taking any further action
- Do not make architectural or scope decisions unilaterally. When intent is unclear, ask before
  editing

Bad (silent tool execution):

> [No message text; agent calls five tools]

Good (announces intent):

> "Reading the three config files to find the mismatch."
>
> [Agent calls tools]

## Detailed Instructions

If the execution environment exposes any available skills that clearly apply to the task, load the
most specific applicable skill before editing or analysis. Do not assume any project-tracked skills
exist.

When instructions conflict, prefer actual repository configuration and the nearest local README over
broader convention documents. Ask the user before changing scope or architecture.

Read the durable project context before non-trivial work:

1. [`README.md`](README.md)
2. [`CONTRIBUTING.md`](CONTRIBUTING.md)
3. [`docs/README.md`](docs/README.md)

For specific guidelines, see:

- [Version Control](docs/conventions/version-control.md)
- [Documentation](docs/conventions/documentation.md)
- [Diagrams](docs/conventions/diagrams.md)
- [Rust](docs/conventions/rust.md)
- [Shell](docs/conventions/shell.md)
- [TOML](docs/conventions/toml.md)
- [YAML](docs/conventions/yaml.md)
- [Compiler Architecture](docs/architecture/README.md)
- [Language Grammar](docs/language/GRAMMAR.md)
- [Language Specification](docs/language/SPECIFICATION.md)

## Subtree Instructions

Read the nearest tracked `README.md` before editing under that path when local context exists.

Use these trigger rules to load only the smallest relevant durable context for the task:

- Rust source, crate manifests, or Cargo work — read
  [`docs/conventions/rust.md`](docs/conventions/rust.md)
- Git state, commits, branches, or review flows — read
  [`docs/conventions/version-control.md`](docs/conventions/version-control.md)
- Markdown, README files, or documentation edits — read
  [`docs/conventions/documentation.md`](docs/conventions/documentation.md)
- Diagrams or architecture visualization — read
  [`docs/conventions/diagrams.md`](docs/conventions/diagrams.md)
- Shell scripts or embedded shell — read [`docs/conventions/shell.md`](docs/conventions/shell.md)
- TOML configuration — read [`docs/conventions/toml.md`](docs/conventions/toml.md)
- YAML or GitHub configuration — read [`docs/conventions/yaml.md`](docs/conventions/yaml.md)
- Compiler architecture or crate boundaries — read
  [`docs/architecture/README.md`](docs/architecture/README.md)
- Language syntax or semantics — read [`docs/language/GRAMMAR.md`](docs/language/GRAMMAR.md) and
  [`docs/language/SPECIFICATION.md`](docs/language/SPECIFICATION.md)
- Language decision records — read [`docs/tldr/README.md`](docs/tldr/README.md)
