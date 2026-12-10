# Contributing to Typhon

Thank you for your interest in contributing to Typhon! This guide points to the durable project
conventions, architecture rules, and validation commands used by contributors.

## Development Setup

### Prerequisites

- Rust 1.100.1 with Cargo and Rustup (selected by [`rust-toolchain.toml`](rust-toolchain.toml))
- Pinned nightly rustfmt for the unstable options in `rustfmt.toml`
  (`rustup toolchain install nightly-2026-12-08 --profile minimal --component rustfmt`)
- LLVM 18.1.8 or a compatible LLVM 18.1 release
- Git

The repository pins the stable compiler used for development, tests, and Clippy. Rustup selects it
from the toolchain file; changing the global default is unnecessary. This pin is not a separately
tested minimum supported Rust version.

The formatter pin `nightly-2026-12-08` provides the compiler identity
`rustc 1.102.0-nightly (0d885462f 2026-12-07)`. Nightly toolchain names use the distribution date;
this compiler commit is distributed the next day. The pin is for formatting only, not a change to
the stable toolchain used for builds, tests, and Clippy. See the
[Rust formatting conventions](docs/conventions/rust.md#formatting-and-lints) for the configured
options.

### Getting Started

1. Fork the repository on GitHub
2. Clone your fork:

   ```shell
   git clone https://github.com/your-username/typhon.git
   cd typhon
   ```

3. Install LLVM dependencies:

   ```shell
   # Ubuntu/Debian
   sudo apt-get install llvm-18-dev libclang-18-dev
   export LLVM_SYS_181_PREFIX=/usr/lib/llvm-18

   # macOS with Homebrew
   brew install llvm@18
   export LLVM_SYS_181_PREFIX="$(brew --prefix llvm@18)"
   ```

4. Build the workspace:

   ```shell
   cargo build --workspace
   ```

5. Run tests:

   ```shell
   cargo test --workspace
   ```

## Project Structure

- [`crates/`](crates/): Rust crates for the compiler, runtime, standard library, CLI, REPL, and LSP
- [`docs/language/`](docs/language/): language specification and grammar
- [`docs/architecture/`](docs/architecture/): compiler architecture and cross-crate rules
- [`docs/conventions/`](docs/conventions/): shared project conventions
- [`docs/tldr/`](docs/tldr/): Typhon language decision records
- [`examples/`](examples/): example Typhon programs

## Core Documentation

Read the focused document that matches the change:

- [Rust conventions](docs/conventions/rust.md) for Rust source, Cargo manifests, tests, and examples
- [Rust structure](docs/conventions/rust-structure.md) for module layout, declaration ordering,
  imports, and statement whitespace
- [Rust testing](docs/conventions/rust-testing.md) for test attributes, fixture location and
  injection, named cases, and advisory opportunities
- [Compiler stage boundaries](docs/architecture/compiler-stage-boundaries.md) for crate ownership
  and dependency direction
- [Compiler source conventions](docs/conventions/compiler.md) for node-family organization and
  generic stage traits
- [Compiler testing architecture](docs/architecture/compiler-testing.md) for stage-local testing,
  fixtures, diagnostics, snapshots, and end-to-end coverage
- [Documentation conventions](docs/conventions/documentation.md) for Markdown, README files, and
  Rustdoc sections
- [Version control conventions](docs/conventions/version-control.md) for branches, commits, pull
  request descriptions, and validation expectations

## Development Commands

This section is the canonical development command list. Run commands directly from the workspace
root. There is no project task runner. Use the smallest useful validation while iterating:

| Task                  | Command                                                                          |
| --------------------- | -------------------------------------------------------------------------------- |
| Build workspace       | `cargo build --workspace`                                                        |
| Typecheck workspace   | `cargo check --workspace`                                                        |
| Test workspace        | `cargo test --workspace`                                                         |
| Check Rust formatting | `cargo +nightly-2026-12-08 fmt --all -- --check`                                 |
| Lint Rust strictly    | `cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings` |
| Run CLI help          | `cargo run --package typhon -- --help`                                           |
| Run REPL              | `cargo run --package typhon`                                                     |

Builds and tests use stable Rust and LLVM 18.1; Clippy also remains on stable Rust. Only formatting
uses the pinned nightly toolchain. For crate-specific work, replace `--workspace` with
`--package <crate name>`; for formatting, replace `--all` with `--package <crate name>`.

Install Prettier, markdownlint-cli2, Taplo, yamllint, actionlint, ShellCheck, and cargo-deny when
the changed files need their checks. Run documentation, configuration, and dependency-policy checks
directly:

```shell
git ls-files -z -- '*.md' | xargs -0 prettier --check
git ls-files -z -- '*.md' | xargs -0 markdownlint-cli2
git ls-files -z -- '*.toml' | xargs -0 taplo format --check
git ls-files -z -- '*.yml' '*.yaml' '.yamllint' | xargs -0 yamllint
actionlint
cargo deny --locked check --warn banned
```

The `git ls-files` commands cover tracked files only. Validate every changed or newly created file
by explicit path as well, including untracked additions intended for the change. Choose the relevant
checks, for example:

```shell
prettier --check docs/conventions/documentation.md
markdownlint-cli2 docs/conventions/documentation.md
taplo format --check Cargo.toml
yamllint .github/dependabot.yml
```

Substitute the actual changed paths, including new files, and confirm the tools checked them rather
than silently ignoring them. Keep unrelated local-only files outside the validation scope. See the
focused conventions for additional checks such as shell validation.

The generic dependency policy in [`deny.toml`](deny.toml) checks advisories, dependency bans and
duplicates, licenses, and allowed sources across all features and targets, including development
dependencies. For a focused compiler-stage isolation report, run
`cargo deny check --warn banned bans`. The `--warn banned` override makes matched stage-ban
diagnostics advisory; it does not suppress unrelated advisory, license, source, or wildcard
failures. See the [dependency policy conventions](docs/conventions/rust.md#dependency-policy).

Strict workspace lint debt and existing compiler-stage graph/dependency-policy debt remain. These
commands report that debt; they describe available checks, not a claim that full gates pass. Report
which checks ran, their results, and any known failures separately. Documentation or policy
configuration updates alone do not resolve existing graph or dependency issues.

The additional
[Rust review policies](docs/conventions/rust.md#review-policy-versus-installed-checks) are blocking
unless explicitly advisory or threshold-based. Current tooling does not mechanically cover all of
these requirements. Do not equate a successful formatter, compiler, or advisory script with complete
policy coverage. Requirements without mechanical checks still need manual review.

## Continuous Integration

Continuous integration (CI) separates checks by category:

- [Build](.github/workflows/build.yml): workspace typechecking and builds.
- [Test](.github/workflows/test.yml): workspace tests, including doctests.
- [Format](.github/workflows/format.yml): independent rustfmt, Taplo, and Prettier jobs.
- [Lint](.github/workflows/lint.yml): independent strict Clippy, markdownlint, yamllint, and
  actionlint jobs.
- [Dependencies](.github/workflows/dependencies.yml): PR-only `actions/dependency-review-action` and
  the full cargo-deny policy on pull requests and pushes.

Rust compilation, tests, and Clippy read the stable Rust pin from
[`rust-toolchain.toml`](rust-toolchain.toml) and use the current LLVM 18.1 backend. The rustfmt,
cargo-deny, Taplo, Prettier, markdownlint, and actionlint version pins live in `env` on their
consuming jobs; only rustfmt uses nightly Rust. The Linux runner is `ubuntu-24.04`, and yamllint
uses its distribution package rather than an explicit version pin. The macOS setup above is for
local development, not a CI matrix.

Workflows and jobs report independently and reuse compatible Cargo caches where possible. Tests do
not depend on build or Clippy success. The [development commands](#development-commands) remain
canonical. The full dependency check uses `cargo deny --locked check --warn banned`: matched stage
bans are advisory, but advisory, license, source, and wildcard errors still fail.

Strict Clippy and dependency-policy debt remain; these gates have no success overrides.
Documentation-site deployment and benchmarks are not part of these checks.

## Project Guidance

[AGENTS.md](AGENTS.md) is the agent entry point; humans and agents share the linked conventions,
architecture documents, and crate READMEs. Read the smallest relevant context for a task. Keep
cross-cutting rules in the shared conventions. Scoped `AGENTS.md` files define required local
structure and agent workflow; crate READMEs describe current responsibilities, APIs, and
limitations. Record language design decisions in
[Typhon language decision records](docs/tldr/README.md).

## Pull Request Process

1. Create a branch following [version control conventions](docs/conventions/version-control.md)
2. Make focused, reviewable changes
3. Update tests and documentation when behavior changes
4. Run the validation commands that match the changed files
5. Summarize the change, motivation, and validation in the pull request description
6. Address review feedback with focused follow-up commits

## License

By contributing to Typhon, you agree that your contributions are licensed under the project's
Apache-2.0 license.
