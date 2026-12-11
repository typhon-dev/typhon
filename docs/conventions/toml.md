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
- Inherit the registry-publication setting with `publish.workspace = true`
- Use `lints.workspace = true`
- Use dependencies from `[workspace.dependencies]` rather than duplicating versions
- Keep crate-specific metadata concise and accurate
- Avoid introducing dependency cycles

Workspace packages are not published to Cargo registries: `[workspace.package]` sets
`publish = false`, and every member must explicitly inherit it. Executable distribution is separate
from registry publication. Internal dependencies use centrally declared local paths without version
requirements; external dependency versions remain at the workspace root. Package versions still
inherit from `[workspace.package]`. This setting does not prevent external use of public source
APIs.

For dependencies that expose default features, disable default features in the root workspace
manifest with `default-features = false`, including dependencies whose `default` feature is
currently empty. Keep explicit feature selections out of `[workspace.dependencies]`; declare only
the features needed by each consumer in its own dependency table, alongside `workspace = true`. Do
not re-enable the aggregate `default` feature or broad bundles such as Tokio's `full` in place of
auditing actual requirements. Dependencies used only for import guards need no optional features
solely to preserve their previous defaults.

Audit source usage and intended behavior when selecting features, including CLI help and errors,
logging filters, persistent REPL history, supported LLVM targets, and intentional acceleration.
Recheck feature definitions when changing dependency versions. Cargo features are additive:
transitive dependencies can still enable features disabled by a direct workspace declaration. This
policy controls direct feature requests; it does not guarantee a default-free resolved graph or
eliminate duplicate package versions.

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

When changing dependency features, also check each affected package separately with its relevant
targets; a workspace-wide check can hide missing declarations through feature unification:

```shell
cargo check --package typhon-parser --all-targets --all-features --locked
```

Review the resolved feature graph and lockfile diff, and run tests for affected behavior. A
successful build does not establish that optional runtime behavior or performance has been
preserved.
