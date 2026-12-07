# Rust Conventions

This document outlines the Rust conventions for the Typhon project.

Use it when changing Rust source, crate manifests, Cargo workspace metadata, Rust tests, examples,
or crate-level documentation.

## Workspace Configuration

Typhon is a Cargo workspace using Rust 2024 and resolver version 3. Workspace metadata,
dependencies, and lint settings live in the root [`Cargo.toml`](../../Cargo.toml).

Every crate should:

- Use Rust 2024 through workspace package metadata
- Inherit workspace dependencies where possible
- Inherit workspace lints with `lints.workspace = true`
- Avoid introducing dependency cycles between crates
- Keep crate manifests aligned with workspace package metadata

## Formatting

Rust formatting is defined by [`rustfmt.toml`](../../rustfmt.toml):

- Edition and style edition are `2024`
- Maximum width is 100 columns
- Use Unix newlines
- Use four spaces for indentation
- Use maximum-width small-item heuristics (`use_small_heuristics = "Max"`)
- Reorder imports and modules
- Use field-init shorthand and try shorthand
- Group imports by standard library, external crates, and crate-local imports
- Use module-level import granularity
- Use horizontal-or-vertical import layouts (`imports_layout = "HorizontalVertical"`)
- Reorder implementation items when formatting
- Prefer opening braces on the same line (`brace_style = "PreferSameLine"`)
- Wrap comments with a 100-column comment width (`wrap_comments = true`, `comment_width = 100`)
- Enable line-overflow errors (`error_on_line_overflow = true`)
- Allow delimited-expression overflow (`overflow_delimited_expr = true`)
- Permit single-line `where` clauses (`where_single_line = true`)

Format Rust with:

```shell
cargo +nightly-2026-12-08 fmt --all
```

The pinned formatter toolchain is `nightly-2026-12-08`, which provides the requested compiler
identity `rustc 1.102.0-nightly (0d885462f 2026-12-07)`. The nightly label records the distribution
date, not the compiler commit date: this identity is distributed the next day. Use the exact pin
rather than deriving a toolchain name from the date printed by `rustc`.

The project enables `unstable_features = true` for the configured nightly rustfmt options. Builds,
tests, and Clippy continue to use the stable toolchain selected by
[`rust-toolchain.toml`](../../rust-toolchain.toml); the formatter pin does not change them. Run all
Cargo commands from the workspace root. See the
[contributor prerequisites](../../CONTRIBUTING.md#prerequisites) for the formatter installation
command.

## Lints

Workspace lints in [`Cargo.toml`](../../Cargo.toml) and thresholds in
[`clippy.toml`](../../clippy.toml) are part of the coding standard.

Important lint expectations:

- `unsafe_op_in_unsafe_fn` is denied
- Rust nonstandard style is denied
- Rustdoc bare URLs and broken intra-doc links are denied
- Clippy correctness lints are denied
- Clippy warns for all, cargo, complexity, nursery, pedantic, performance, and style categories
- Clippy denies undocumented unsafe blocks and missing safety docs
- Clippy denies suspicious operation groupings and derived `PartialEq` without `Eq`
- Clippy enforces configured ordering inside enums, structs, and traits
- Trait associated items use the configured kind order: constants, types, then functions

Module-item group ordering is configured in `clippy.toml`, but `source-item-ordering` currently
selects only enums, structs, and traits, not modules. Follow the documented module layout below; do
not describe module-group ordering as an active Clippy gate.

Project thresholds:

| Setting                        | Value |
| ------------------------------ | ----- |
| Cognitive complexity threshold | 15    |
| Excessive nesting threshold    | 4     |
| Too many arguments threshold   | 6     |
| Too many lines threshold       | 200   |
| Enum variant size threshold    | 100   |
| Absolute paths max segments    | 2     |

Use descriptive names; the authoritative disallowed-name list is in `clippy.toml`.

All five disallowed methods include a rationale in their Clippy diagnostics:

| Method                     | Rationale and alternative                                                                                                 |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `std::env::remove_var`     | Environment mutation is unsafe in multithreaded programs; avoid changing process-wide environment state.                  |
| `std::env::set_var`        | Environment mutation is unsafe in multithreaded programs; avoid changing process-wide environment state.                  |
| `std::env::temp_dir`       | Use `tempfile` for securely managed temporary files and directories rather than managing shared temporary paths directly. |
| `std::panic::catch_unwind` | Release builds use `panic = "abort"`, so panics abort rather than unwind and cannot be caught.                            |
| `std::thread::spawn`       | Use `std::thread::Builder` to name threads and handle thread-creation errors.                                             |

Run Rust linting with:

```shell
cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings
```

Strict workspace lint debt remains. Running this command is not evidence of a passing full gate;
report its actual results and known failures.

## Dependency Policy

The generic dependency policy in [`deny.toml`](../../deny.toml) checks security advisories,
dependency bans and duplicate versions, license requirements, and allowed dependency sources. It
includes all features, development dependencies, and all target graphs rather than just the host
target. Advisory checks include unmaintained transitive crates and yanked releases; license and
source rules also apply to unpublished workspace crates.

Run all dependency-policy checks with:

```shell
cargo deny check --warn banned
```

For only the compiler-stage isolation advisory report, run:

```shell
cargo deny check --warn banned bans
```

The `--warn banned` override downgrades matched stage-ban diagnostics, not every dependency-policy
failure. Unrelated advisory, license, source, and wildcard errors still fail their checks;
duplicate-version warnings still need review.

These commands report existing compiler-stage graph and dependency-policy debt. Updating the policy
does not repair that debt or demonstrate a passing full gate. Record the actual results, distinguish
stage-isolation advisories from other failures, and handle graph or dependency remediation as
separate scoped work.

## Module Layout

Use Rust 2018+ module grouping:

```text
parser.rs
parser/context.rs
parser/expressions.rs
```

Do not create new `mod.rs` files. Convert legacy `mod.rs` files when touching surrounding module
structure.

Treat `lib.rs`, legacy `mod.rs`, and same-named parent module files as routing tables only. Keep
routing files limited to module docs, attributes, declarations, selective facade re-exports, and
lint or dependency marker imports.

Do not put business logic, type definitions, trait definitions, enum definitions, implementations,
tests, constants, or implementation imports in routing files.

## Module Export and Import Conventions

Follow these export rules strictly:

- Keep public APIs shallow and intentional; prefer one clear module segment where practical
- Export only the items intended for downstream crates or users
- Prefer selective `pub use module::{Item, OtherItem};` re-exports in root routing files
- Do not use wildcard re-exports in `lib.rs` or root routing files
- Wildcard exports from submodules are allowed when they keep family-level module routing concise
- Do not create root-level APIs from `lib.rs` only to preserve old paths
- Do not hide module ownership with broad root-level facade exports
- Keep implementation details private to the owning module or crate
- When a module owns a concept, expose that concept from the owning module rather than from an
  unrelated parent
- Keep re-export ordering deterministic and alphabetized where semantic grouping does not matter
- Document facade modules when their purpose is not obvious

External crate imports should use exactly one module segment between crate name and member name:

```rust
// CORRECT
use some_crate::module::Member;

// INCORRECT
use some_crate::Member;
use some_other_crate::module::submodule::Member;
```

To that end, crate exports must support this import shape when considering export patterns.

Do not use deeper import paths for external crates unless an upstream crate exposes no stable
one-module path for the item.

Standard-library imports must stop at the module level. Reference members through the imported
module:

```rust
// CORRECT
use core::error;
use std::{fmt, sync};

let value: sync::Arc<dyn error::Error>;

// INCORRECT
use std::path::{Path, PathBuf};
use std::sync::Arc;
```

## Member Ordering

Within each module file, organize declarations by kind and name, not by visibility:

1. Modules
2. Constants and statics
3. Traits
4. Enums
5. Structs
6. Types and unions
7. Functions
8. Tests in a `#[cfg(test)]` module

Keep every `impl` block directly after the declaration it implements or belongs to. Within `impl`
blocks, order methods as constructors, instance methods alphabetized, then associated functions
alphabetized.

When semantic order does not matter, keep enum variants and match arms alphabetized to reduce diff
noise and make missing cases easier to spot.

## Code Layout Patterns

### Happy Path Left

Keep the main execution flow, or success path, at the lowest indentation level:

1. **Guard Clauses First** - Check for errors at the beginning and return early
2. **Minimize Nesting** - Avoid deeply nested conditional blocks
3. **Error Handling First** - Handle errors before processing main logic
4. **Left-Aligned Success Path** - Keep primary execution flow aligned left

Example:

```rust
// FORBIDDEN: Nested success path
fn process_data(data: Option<Vec<String>>) -> Result<String, Error> {
    if let Some(items) = data {
        if !items.is_empty() {
            let processed = items.join(", ");

            return Ok(processed);
        } else {
            return Err(Error::EmptyData);
        }
    } else {
        return Err(Error::NoData);
    }
}

// REQUIRED: Guard clauses, left-aligned success path
fn process_data(data: Option<Vec<String>>) -> Result<String, Error> {
    let items = data.ok_or(Error::NoData)?;

    if items.is_empty() {
        return Err(Error::EmptyData);
    }

    let processed = items.join(", ");

    Ok(processed)
}
```

### Separate Thoughts with Blank Lines

Organize code into logical thoughts separated by blank lines:

1. **Control Statement Separation**
   - Blank line required before `return`, `break`, and `continue`
   - Exception: when these are the only statement in the block
2. **Variable Declaration Grouping**
   - Related variable declarations should be grouped without blank lines
   - Blank line required between declarations and other thoughts
3. **Block Separation**
   - Blank lines required before and after block statements
   - Exception: when the block is the only statement in the surrounding block

Example:

```rust
// FORBIDDEN: No blank lines
fn calculate_total(prices: Vec<f64>) -> f64 {
    let tax_rate = 0.08;
    let subtotal: f64 = prices.iter().sum();
    let tax = subtotal * tax_rate;
    let total = subtotal + tax;
    return total;
}

// REQUIRED: Proper blank line separation
fn calculate_total(prices: Vec<f64>) -> f64 {
    let tax_rate = 0.08;
    let subtotal: f64 = prices.iter().sum();
    let tax = subtotal * tax_rate;
    let total = subtotal + tax;

    total
}

// REQUIRED: Blank lines around blocks
fn process_value(value: i32) {
    let threshold = 10;

    if value > threshold {
        println!("Value exceeds threshold");
    }

    println!("Processing complete");
}
```

## Error Handling

- Use `thiserror` for library error enums
- Use `anyhow` only at application or composition boundaries
- Libraries should expose specific error types rather than erasing error details
- Prefer `?` for error propagation where it preserves context
- Avoid `.unwrap()` and `.expect()` in production code unless the invariant is local and documented
- Document public fallible APIs with Rustdoc `## Errors` sections
- Document public APIs that can panic with Rustdoc `## Panics` sections

See [`documentation conventions`](documentation.md) for Rustdoc section formatting.

## Safety

- Minimize `unsafe` usage
- Add a `// SAFETY:` comment for every unsafe block
- Document public unsafe functions with a Rustdoc `## Safety` section
- Keep ownership and lifetime assumptions local and documented
- Do not panic across foreign function interface boundaries

## Testing

- Place unit tests in a `#[cfg(test)]` module at the end of the source file
- Place integration tests in `tests/` at the crate root
- Prefer descriptive test names following `test_<function_name>_<scenario>_<expectation>`
- Cover success paths, error paths, edge cases, and diagnostic quality
- Use `rstest`, `proptest`, `insta`, `criterion`, and mutation testing where they fit the behavior
- Keep stage-local compiler tests isolated as described in
  [`compiler testing architecture`](../architecture/compiler-testing.md)

## Placeholder Policy

Write complete implementations. Do not leave placeholder logic or incomplete TODO comments.

TODOs are allowed only for explicitly blocked future work with a clear blocker and expected
follow-up. Avoid test-double terminology in identifiers, modules, files, helpers, fixtures,
comments, or documentation; follow the naming restrictions in `clippy.toml` and the
[documentation conventions](documentation.md#placeholder-and-todo-policy).

## Validation

Use the smallest useful checks while iterating:

```shell
cargo +nightly-2026-12-08 fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --no-deps -- -D warnings
cargo check --workspace
cargo test --workspace
```

For one crate, replace `--workspace` (or `--all` for formatting) with `--package <crate name>`.
