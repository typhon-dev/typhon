# TOML Conventions

This document outlines TOML conventions for the Typhon project.

Use it for Cargo manifests, formatter configuration, Taplo configuration, and other TOML files.

## Project Configuration

TOML formatting is defined by [`.taplo.toml`](../../.taplo.toml). The configuration applies to all
`**/*.toml` files.

If a nearer Taplo-compatible configuration is introduced for a subtree, follow the nearest
applicable configuration unless project documentation defines a different precedence.

Use the configuration file for exact option values and file-specific overrides rather than a
separate option inventory in this guide.

Format TOML with:

```shell
git ls-files -z -- '*.toml' | xargs -0 taplo format
```

Check TOML formatting with:

```shell
git ls-files -z -- '*.toml' | xargs -0 taplo format --check
```

## Structure

- Use nested table form for all structured values
- Do not use inline table form anywhere in project TOML files
- Prefer explicit tables such as `[workspace]` and `[workspace.dependencies]`
- Keep related keys together
- Use one blank line between logical sections
- Use comments only when they add project context
- Keep arrays readable; allow Taplo to expand and reorder arrays according to project config
- Keep configuration complete and ready to use

## Cargo Workspace Manifests

The root [`Cargo.toml`](../../Cargo.toml) owns workspace-wide package metadata, dependencies, and
lint configuration.

Crate manifests should:

- Inherit package metadata from `[workspace.package]` when possible
- Use `lints.workspace = true`
- Use dependencies from `[workspace.dependencies]` rather than duplicating versions
- Keep crate-specific metadata concise and accurate
- Avoid introducing dependency cycles

For dependencies that expose default features, disable default features in the root workspace
manifest with `default-features = false`. Declare only the specific required features at the crate
level. This keeps feature selection local to the crate that needs it and helps to minimize duplicate
crate versions in the dependency graph.

Example crate lint inheritance:

```toml
lints.workspace = true
```

## Formatting Examples

Use aligned keys and indented entries, matching Taplo output:

```toml
[package]
  description = "Parser for the Typhon programming language"
  edition     = "2024"
  name        = "typhon-parser"
  version     = "0.1.0"

[lints]
  workspace = true
```

Use nested tables for dependency declarations:

```toml
[workspace.dependencies.serde]
  default-features = false
  version          = "1.0"
```

Declare crate-specific features in the crate manifest using nested tables:

```toml
[dependencies]

  [dependencies.serde]
    features  = ["derive"]
    workspace = true
```

Do not use inline dependency tables:

```toml
# Do not use this form.
serde = { workspace = true, features = ["derive"] }
```

## Placeholder Policy

Do not leave placeholder TOML configuration. If a setting cannot be completed yet, omit it until the
real value is known unless the configuration file requires the key to exist.

When blocked future work must be documented, include a dated comment with the blocker and expected
follow-up.

## Validation

For TOML-only changes, check changed and newly created files by explicit path:

```shell
taplo format --check <file>
```

Also use the tracked-file scan when broad verification is appropriate:

```shell
git ls-files -z -- '*.toml' | xargs -0 taplo format --check
```

The tracked-file scan omits untracked additions. Confirm the formatter actually processed every
intended path, including new files; respect its configured exclusions for unrelated local files.

For Cargo manifest changes, also run an appropriate Cargo check, such as:

```shell
cargo check --workspace
```
