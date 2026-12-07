# Version Control Conventions

This document outlines the version control conventions for the Typhon project.

## Core Principles

- Use atomic commits: each commit should represent one logical change
- Prefer descriptive messages that explain what changed and why
- Keep style and validation failures out of the index when practical
- Do not push, rebase, force push, or perform destructive branch cleanup without explicit maintainer
  approval

## Commit Messages

Typhon uses Conventional Commits.

Subject format:

```text
<type>(<scope>): <description>
```

Use the shorter form when a scope adds no useful context:

```text
<type>: <description>
```

Requirements:

- Keep the subject line at or under 50 characters when possible
- Omit scope when it only repeats the type or description
- Use imperative mood in the subject and body bullets
- Separate the subject from the body with one blank line
- Keep body lines at or under 72 characters
- Use at most five body bullets
- Do not use nested body bullets

Allowed types:

| Type       | Use for                                      |
| ---------- | -------------------------------------------- |
| `feat`     | User-visible features                        |
| `fix`      | Bug fixes                                    |
| `docs`     | Documentation-only changes                   |
| `style`    | Formatting-only changes                      |
| `refactor` | Behavior-preserving code restructuring       |
| `perf`     | Performance improvements                     |
| `test`     | Test additions or updates                    |
| `chore`    | Maintenance tasks                            |
| `ci`       | Continuous integration or automation changes |

Example:

```text
docs: reorganize contributor guidance

- move scoped instructions into README files
- add shared conventions for docs and tooling
- document compiler architecture boundaries
```

## Branch Naming

Use kebab-case branch names prefixed by the work type:

```text
<type>/<short-description>
```

Examples:

- `feat/parser-error-recovery`
- `fix/mir-terminator-validation`
- `docs/conventions-reorganization`
- `refactor/ast-node-family-modules`

## Pull Request Descriptions

A useful pull request description should include:

- Summary of the user-visible or maintainer-visible change
- Motivation and context
- Important implementation notes
- Validation performed
- Follow-up work, if any, with owner and blocker context

## Pre-Commit Validation

Choose validation based on changed files:

| Change type                   | Useful checks                                                                               |
| ----------------------------- | ------------------------------------------------------------------------------------------- |
| Rust source or Cargo metadata | `cargo +nightly-2026-12-08 fmt --all -- --check`, `cargo check --workspace`, targeted tests |
| Markdown documentation        | `prettier --check <file>`, `markdownlint-cli2 <file>`                                       |
| YAML or GitHub config         | `yamllint <file>`                                                                           |
| Broad multi-domain work       | Applicable direct checks from [CONTRIBUTING.md](../../CONTRIBUTING.md#development-commands) |

Run Rust checks only when Rust source or Cargo metadata changes. Include
`cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings` for strict Rust
linting, and report existing lint debt separately rather than claiming a full gate passes.
