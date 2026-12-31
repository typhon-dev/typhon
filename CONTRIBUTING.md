# Contributing to Typhon

Thank you for your interest in contributing to Typhon! This guide points to the durable project
conventions, architecture rules, and validation commands used by contributors.

## Development Setup

### Prerequisites

- Rust 1.100.1 with Cargo and Rustup (selected by [`rust-toolchain.toml`](rust-toolchain.toml))
- Pinned nightly rustfmt for the unstable options in `rustfmt.toml`
  (`rustup toolchain install nightly-2026-12-08 --profile minimal --component rustfmt`)
- LLVM 23.1 with shared libraries and a host C compiler (Clang on macOS, GCC on Linux)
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

3. Install LLVM 23.1 for your host. On Ubuntu 24.04, first configure the
   [LLVM project’s Noble repository](https://apt.llvm.org/) for `llvm-toolchain-noble-23`. The
   [CI setup script](.github/scripts/install-llvm.sh) shows the repository and key checks. On macOS,
   use the Homebrew formula providing 23.1 and install the Xcode command-line tools.

   ```shell
   # Ubuntu 24.04 with the LLVM repository enabled
   sudo apt-get install build-essential clang-23 llvm-23-dev
   export LLVM_SYS_231_PREFIX=/usr/lib/llvm-23

   # macOS while Homebrew's llvm formula provides 23.1
   brew install llvm
   export LLVM_SYS_231_PREFIX="$(brew --prefix llvm)"
   ```

   Run `just tools::llvm` or check `"$LLVM_SYS_231_PREFIX/bin/llvm-config" --version` and
   `"$LLVM_SYS_231_PREFIX/bin/llvm-config" --link-shared --libs core`. Keep the matching shared
   library installed and visible to the host loader when running the compiler or its tests.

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
- [`tools/tydi/`](tools/tydi/README.md): Rust linting, formatting, and Cargo manifest checks
- [`docs/cli/SPEC.md`](docs/cli/SPEC.md): proposed CLI behavior, distinct from the
  [current commands](crates/typhon/README.md)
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
  injection, named cases, and shared setup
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
root. Use the smallest useful validation while iterating:

| Task                  | Command                                                                                   |
| --------------------- | ----------------------------------------------------------------------------------------- |
| Build workspace       | `cargo build --workspace`                                                                 |
| Typecheck workspace   | `cargo check --workspace`                                                                 |
| Test workspace        | `cargo test --workspace`                                                                  |
| Check rustfmt         | `cargo +nightly-2026-12-08 fmt --all -- --check`                                          |
| Check Rust spacing    | `cargo run --locked --release --package tydi -- fmt --check --workspace`                  |
| Run strict Clippy     | `cargo clippy --workspace --locked --all-targets --all-features --no-deps -- -D warnings` |
| Lint workspace policy | `cargo run --locked --release --package tydi -- lint --workspace`                         |
| Run CLI help          | `cargo run --package typhon -- --help`                                                    |
| Run compiler help     | `cargo run --package typhon-compiler --bin tyc -- --help`                                 |
| Run REPL              | `cargo run --package typhon`                                                              |

Only rustfmt uses nightly Rust. Run both formatting checks and both lint checks. To narrow a
workspace command, replace `--workspace` (or rustfmt's `--all`) with `--package <crate name>`. For
tydi, change the selection **after** `--`; the first `--package tydi` selects the tool.

For native commands, install the relevant utilities on `PATH`. Alternatively, use
[Just's checkout-local tools](#checkout-local-tools). Run documentation, configuration, and
dependency-policy checks directly:

```shell
git ls-files -z -- '*.md' | xargs -0 prettier --check
git ls-files -z -- '*.md' | xargs -0 markdownlint-cli2
git ls-files -z -- '*.toml' | xargs -0 taplo format --check
git ls-files -z -- '*.yml' '*.yaml' '.yamllint' | xargs -0 yamllint
actionlint
cargo deny --locked check --warn banned
```

To reproduce CI's local link check, install Lychee 0.25.0 separately and run:

```shell
git ls-files -z -- '*.md' | xargs -0 lychee --offline --include-fragments --no-progress --
```

This check does not contact linked sites. Manual runs of the lint workflow on `main` also check
public links. Run `RUSTDOCFLAGS="-D warnings" just build::doc` to reproduce the API documentation
build. These checks are separate from `just verify`.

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
`cargo deny --locked check --warn banned bans`. The `--warn banned` override makes matched stage-ban
diagnostics advisory; it does not suppress unrelated advisory, license, source, or wildcard
failures. See the [dependency policy conventions](docs/conventions/rust.md#dependency-policy).

A passing dependency check can still report
[cross-stage test dependencies](docs/architecture/compiler-testing.md#stage-dependency-report) and
unused wrapper allowances. Report these separately from failures.

The additional
[Rust review policies](docs/conventions/rust.md#review-policy-versus-installed-checks) are blocking
unless explicitly advisory or threshold-based. Current tooling does not mechanically cover all of
these requirements. Review policies without mechanical checks manually.

### Optional Just workflows

Install [Just](https://just.systems/man/en/packages.html) separately to use the shortcuts below. The
recipes target Just 1.60.0 and Bash. Run `just` for the full command list, `just tools` (or
`just doctor`) for prerequisites, or `just --usage build::check` for option help. Each module has a
default operation. Use `just --list <module>` to list its commands without running it. Paths are
relative to the workspace root, including when you invoke Just inside a crate.

| Shortcut                           | Native operation                                                 |
| ---------------------------------- | ---------------------------------------------------------------- |
| `just build`                       | `cargo build --workspace`                                        |
| `just check -p typhon-source`      | `cargo check --package typhon-source`                            |
| `just test`                        | `cargo test --workspace`                                         |
| `just test::package typhon-parser` | `cargo test --package typhon-parser`                             |
| `just run`                         | `cargo run --package typhon -- --help`                           |
| `just run::compiler --help`        | `cargo run --package typhon-compiler --bin tyc -- --help`        |
| `just repl`                        | `cargo run --package typhon`                                     |
| `just deps`                        | `cargo tree --locked --workspace`                                |
| `just deps::check`                 | `cargo-deny --locked check --warn banned --hide-inclusion-graph` |

Repeat `-p` or `--package` to select several packages, for example
`just check -p typhon-source -p typhon-lexer`. For `test::package`, list the names directly:
`just test::package typhon-source typhon-lexer`. Without a selection, `just check` and `just test`
target the full workspace.

The [VS Code tasks](.vscode/tasks.json) for build, clean, test, lint, formatting and API docs run
these Just recipes from the workspace root. Install Just on the editor's PATH. Coverage tasks use
`cargo llvm-cov` separately.

Run `just format::rust` to apply pinned nightly rustfmt followed by tydi. Add `--check` for a
read-only check, or repeat `-p` to restrict both steps to the same packages. The first failure stops
the recipe. Run `just format::rustfmt` or `just format::tydi` for a single formatter. Both write by
default and accept `--check`.

`just lint::rust` runs strict Clippy followed by tydi. Repeat `-p` to select the same packages for
both steps. Use `just lint::clippy` or `just lint::tydi` for one linter.

`just lint::tydi` checks Typhon-specific source and manifest conventions. It and
`just format::tydi --check` accept `-p`, `--rule`, `-m short` and `-m json`, or explicit Rust paths
instead of `-p`. See [tydi](tools/tydi/README.md) for coverage and examples. Tydi returns 1 for
blocking violations and 2 for operational errors. Local `just verify` includes both tydi formatting
and linting. CI enforces both checks. Test and fixture findings fail the check; file cohesion
remains advisory.

`just format` formats files in place. Use `just format::check` to check without writing or
`just --list format` to list the formatters. For tools that write by default, use
`just format::markdown --check README.md` for a read-only check. Explicit file paths replace
tracked-file discovery and can include new files. `just clean` asks before removing Cargo artifacts.

Use `just check` for a fast type check. Add `--all-targets` to include examples, tests, and
benchmarks. Checks, debug and release builds, `lint::clippy`, and `lint::rust` accept `-m` or
`--message-format` (`human`, `short`, or `json`). For example, `just check -p typhon-parser -m json`
keeps progress on stderr and Cargo JSON on stdout. Use `just lint::clippy --keep-going` to check
independent packages after an error. On `lint::rust`, `--locked` and `--keep-going` apply to Clippy.
Tydi runs only if Clippy succeeds. For a single machine-readable JSON report, run the individual
linter.

#### Focused workflows

- `just deps::tree`, `just deps::duplicates` and `just deps::features` inspect the locked graph
  without updating `Cargo.lock`. Use `just deps::features -p typhon-parser` for one package.
  `just deps::fetch` downloads the locked workspace dependencies.
- `just deps::check` checks all policies. Specify `advisories`, `bans`, `licenses`, or `sources` for
  a focused check. Use `just deps::check bans` in place of the former bans shortcut. It now requires
  the lockfile too. The shorter diagnostics omit inclusion graphs, not findings.
- `just build::doc -p typhon-parser` builds API documentation without dependencies. Add `--open` to
  open it. `just test::doc -p typhon-parser` runs doctests instead.
- `just run::parse` parses the embedded sample. Pass a file such as `examples/hello.ty` to inspect
  its syntax tree instead.
- Add `--no-run` to `test::workspace`, `test::package`, or `test::integration` to compile tests
  without running them. `just test::bench --no-run` builds the parser benchmark; omit `--no-run` to
  measure it.
- `just lint::tydi --rule tests.missing_case_description --rule tests.generic_case_description`
  checks `rstest` case descriptions. Review
  [snapshot changes](docs/architecture/compiler-testing.md#snapshots-and-diagnostics) separately.

#### Full quality gate

`just verify` checks formatting, then runs a locked workspace type check, debug build, and tests
including doctests. Cargo continues across failing test targets (`--no-fail-fast`), but Just stops
at the first failed operation. Next come Actions, Markdown, strict locked Clippy, tydi lint, shell,
YAML, and all locked dependency policies. Run individual commands for independent results.
Documentation builds and benchmarks are opt-in. CI uses native commands. See
[Justfile conventions](docs/conventions/just.md) when editing tasks.

Test recipes default to `INSTA_UPDATE=no`, matching CI. Snapshot mismatches fail verification
without writing snapshot files. For intentional parser changes, run
`INSTA_UPDATE=new just test::package typhon-parser` to generate pending snapshots, then follow the
[parser snapshot review requirements](crates/typhon-parser/tests/fixtures/README.md#parser-snapshot-review-fields).

#### Checkout-local tools

On macOS or Linux (ARM64 or x86-64), start with `just tools::setup`. Supply Just, Bash, Git, Rustup
with its Cargo proxy, LLVM 23.1, curl, tar, npm, and Node.js 22 or newer. An LTS release is
recommended but not required. Node runs Prettier and markdownlint-cli2. Only their installation
needs npm. No Python or Go installation is needed.

- `just doctor` checks prerequisites and reports managed tools without changing anything. Use
  `just doctor --strict` to fail on a missing or mismatched tool, or `just doctor --strict taplo`
  for a focused check. `just tools::versions` shows paths and expected versions.
- `just tools::sync` checks the declared compiler and nightly formatter. Installing missing Rust
  components requires separate consent because Rustup is shared. It does not change the default
  toolchain. Sync also fetches locked workspace dependencies.
- `just tools::install` asks once for all seven tools. `just tools::install taplo` installs or
  corrects only Taplo. Current versions are skipped. Setup checks prerequisites, runs sync and
  installation, then runs strict diagnostics.

Ordinary recipes offer to install missing tools individually. A version mismatch stops the command
and tells you how to correct it. Local recipes use `.tools/bin/`, not a global fallback. Healthy
tools need no installation network access. Prepare the checkout before working offline; Cargo and
dependency-policy checks may still need cached data. Redirected runs cannot install tools. In
`CI=true` or `CI=1`, Just checks the provisioned tools on `PATH` instead. The native CI jobs remain
independent and may use distribution versions of ShellCheck and yamllint.

Installation uses [exact versions](.just/modules/tools.just), locked Cargo installs, standalone
release binaries, and isolated npm prefixes under `.tools/packages/`. npm pins the requested
packages, not their transitive dependencies. The generated `.tools/` directory is Git-ignored.

## Continuous Integration

Continuous integration (CI) separates checks by category:

- [Build](.github/workflows/build.yml): workspace typechecking, builds, and strict Rustdoc.
- [Test](.github/workflows/test.yml): workspace tests, including doctests.
- [Format](.github/workflows/format.yml): independent rustfmt, tydi formatting, Taplo, and Prettier
  jobs.
- [Lint](.github/workflows/lint.yml): independent strict Clippy, tydi lint, markdownlint, link
  checking, yamllint, and actionlint jobs.
- [Dependencies](.github/workflows/dependencies.yml): PR-only `actions/dependency-review-action` and
  the full cargo-deny policy on pull requests and pushes.

Rust compilation, tests, and Clippy read the stable Rust pin from
[`rust-toolchain.toml`](rust-toolchain.toml) and use the current LLVM 23.1 backend. The rustfmt,
cargo-deny, Taplo, Prettier, markdownlint, Lychee, and actionlint version pins live in `env` on
their consuming jobs; only rustfmt uses nightly Rust. The Linux runner is `ubuntu-24.04`, and
yamllint uses its distribution package rather than an explicit version pin. The macOS setup above is
for local development, not a CI matrix.

Workflows and jobs report independently and reuse compatible Cargo caches where possible. Tests do
not depend on build or Clippy success. The [development commands](#development-commands) remain
canonical. The full dependency check uses `cargo deny --locked check --warn banned`: matched stage
bans are advisory, but advisory, license, source, and wildcard errors still fail.

Both tydi jobs build the checker from the checkout and propagate its exit status. Documentation-site
deployment and benchmarks are not part of these checks.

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
