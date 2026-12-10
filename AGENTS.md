# AGENTS.md

Typhon is an experimental, statically typed Python-inspired language implemented in Rust with LLVM.
See [README.md](README.md) for orientation and [ROADMAP.md](ROADMAP.md) for implementation limits.

## Working Rules

- Ask before changing architecture or scope.
- Preserve unrelated work and local-only files. Get authorization before commits, pushes, history
  rewrites, or destructive cleanup. Follow
  [version control conventions](docs/conventions/version-control.md).
- Repository configuration and focused project guidance take precedence over generic style advice;
  they do not override user instructions or tool safety.

## Commands

Use [CONTRIBUTING.md](CONTRIBUTING.md#development-commands) as the canonical command list for
building, checking, testing, formatting, linting, and running the CLI. Run Cargo commands from the
workspace root; use `--package <name>` for targeted checks.

Builds use stable Rust and LLVM 18.1; the pinned nightly is for rustfmt only. Strict lint and
dependency-policy debt remain. Report actual results, not an assumed passing gate. Validate changed
and newly created files by explicit path; tracked-file inventories alone omit untracked additions.

## Load Context by Task

Follow applicable scoped `AGENTS.md` files for required local structure and workflow. Read the
nearest applicable README for current implementation context; it is not a specification of the
required layout. Load only the detail needed for the task:

| Task                                         | Guidance                                                                                              |
| -------------------------------------------- | ----------------------------------------------------------------------------------------------------- |
| Rust source or Cargo                         | [Rust conventions](docs/conventions/rust.md); [crate context](crates/README.md)                       |
| Rust layout or declarations                  | [Rust structure](docs/conventions/rust-structure.md)                                                  |
| Compiler source organization or stage traits | [Compiler source conventions](docs/conventions/compiler.md)                                           |
| Rust tests or fixtures                       | [Rust testing](docs/conventions/rust-testing.md)                                                      |
| Compiler-stage tests or pipeline fixtures    | [Compiler testing](docs/architecture/compiler-testing.md)                                             |
| Compiler or toolchain behavior               | [Stage ownership and coordination](docs/architecture/compiler-stage-boundaries.md#coordination-rules) |
| Compiler architecture or crate boundaries    | [Architecture index](docs/architecture/README.md)                                                     |
| Language syntax or semantics                 | [Grammar](docs/language/GRAMMAR.md); [specification](docs/language/SPECIFICATION.md)                  |
| Language decisions                           | [TLDR index](docs/tldr/README.md)                                                                     |
| Git operations                               | [Version control](docs/conventions/version-control.md)                                                |
| Markdown or Rustdoc                          | [Documentation](docs/conventions/documentation.md)                                                    |
| Diagrams                                     | [Diagrams](docs/conventions/diagrams.md)                                                              |
| Shell                                        | [Shell](docs/conventions/shell.md)                                                                    |
| TOML                                         | [TOML](docs/conventions/toml.md)                                                                      |
| YAML or GitHub configuration                 | [YAML](docs/conventions/yaml.md)                                                                      |

These documents are shared contributor guidance, not a requirement to read the entire collection for
every task.
