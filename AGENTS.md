# Typhon

Typhon is an experimental, statically typed Python-inspired language implemented in Rust with LLVM.
See [README.md](README.md) for orientation and [ROADMAP.md](ROADMAP.md) for implementation limits.

## Working Rules

- Ask before changing architecture or scope. Keep unrelated policy fixes out of focused changes.
- Preserve unrelated work and local-only files. Get authorization before commits, pushes, history
  rewrites, or destructive cleanup.
- Follow applicable scoped `AGENTS.md` files for required local structure and workflow. Read the
  nearest applicable README for current implementation context, not required layout.
- Repository configuration and focused project guidance override generic style advice, not user
  instructions or tool safety.
- Validate changed and new files by explicit path, including untracked additions. Report actual
  results rather than assuming a passing gate.

## Commands

- Always use a Just recipe when one exists, even when contributor docs show native commands. Run
  `just` to list recipes and `just --usage <recipe>` to inspect arguments.
- Use [native commands](CONTRIBUTING.md#development-commands) only for operations without a recipe.
  Run Cargo from the workspace root.
- Use `just verify` for the [full local quality gate](CONTRIBUTING.md#full-quality-gate). Use
  targeted recipes during development.
- Use `just format::rust` for pinned nightly rustfmt followed by tydi. Add `--check` to verify
  without writing. For rustfmt alone use `just format::rustfmt`. Report blockers; never invoke
  `cargo fmt` or `rustfmt` directly.
- Use `just lint::rust --locked` for strict Clippy followed by tydi. For one linter, use
  `just lint::clippy --locked` or `just lint::tydi`.

## Task Guidance

Follow only the routes relevant to the change:

- Rust, Cargo, tests, or fixtures: [Rust conventions](docs/conventions/rust.md).
- Compiler or toolchain behavior, stage ownership, or crate boundaries:
  [Architecture](docs/architecture/README.md).
- Syntax, semantics, or language decisions: [Language](docs/language/README.md).
- Markdown, Rustdoc, diagrams, Just recipes, scripts, or configuration:
  [Conventions](docs/README.md#conventions).
- Git operations: [Version control](docs/conventions/version-control.md). Name branches
  `<type>/<short-description>`; never push vendor-, tool-, or agent-prefixed branches.
