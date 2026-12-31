# Rust Structure and Layout

Use this guide for Rust files, module facades, declaration ordering, imports, and statement layout.
See [Rust conventions](rust.md) for toolchain, dependency, error, and safety policies, and
[Rust testing](rust-testing.md) for test-specific rules.

## Policy and Verification

These are project coding policies, not universal Rust requirements. Unless marked advisory or
threshold-based, they are blocking review requirements. Existing violations are policy debt, not
proof that the rules are mechanically enforced or permission for an unrelated rewrite.

[Tydi](../../tools/tydi/README.md) parses Rust source and reports syntax failures. It checks module
layout, declaration order, and test structure alongside
[rustfmt and Clippy](rust.md#formatting-and-lints). The checks do not resolve every import, macro
expansion, or conditional compilation path. Review ambiguous cases against the actual source and
compiler output.

## Files and Modules

- Begin each authored Rust source file with inner module documentation (`//!`), including tests,
  examples, and benchmarks. Describe the file's responsibility rather than repeating its name.
- Use named parent files with corresponding child directories, not `mod.rs`.
- Keep library roots and module facades as routing tables: documentation, attributes, module
  declarations, imports, and exports. Put implementations in leaf modules. Required procedural-macro
  entry points are exempt from the routing-only requirement.
- Binary entry files such as `src/main.rs` and `src/bin/<name>.rs` may contain the implementation
  directly. If a binary needs to split into submodules to meet the
  [file-length policy](#file-length), keep its entry file as a routing-only facade and put the
  implementation in the child modules.
- Keep facade implementation modules private and prefer explicit named member re-exports. Do not
  re-export module namespaces, including through transitive globs. The documented exhaustive-member
  wildcard exception and library-root restrictions are defined in
  [Rust conventions](rust.md#module-export-and-import-conventions).
- Do not create extracted unit-test filenames ending in `_tests.rs`. Use sibling `tests.rs`, inline
  test modules, or package-root integration tests as described in [Rust testing](rust-testing.md).

## Physical Module Depth

Reject a second filesystem-backed production facade layer inside an existing submodule directory. A
top-level owning module may have a named facade such as `src/expressions.rs` and implementation
leaves under `src/expressions/`. Those leaves must not introduce another production facade and child
directory. This is a blocking review rule, including for AST, parser, analyzer, and MIR-builder
families. Inline module blocks do not count toward this filesystem-depth restriction.

If maintaining the file-length limits appears to require deeper production nesting, review the
responsibility boundary instead:

- If production responsibilities are too broad, extract cohesive functionality into a separate
  sibling module or, where an independent ownership/dependency boundary warrants it, a separate
  crate. Do not create a crate merely to move line counts elsewhere.
- If test code drives the size, extract it into module- or crate-scoped `tests.rs` files. A
  crate-scoped `src/tests.rs` may instead be a routing-only facade over focused test leaves such as
  `src/tests/ssa.rs`. Follow [unit-test organization](rust-testing.md#unit-test-organization).

Do not satisfy line limits by adding wrapper directories, hiding nested modules behind `#[path]`, or
merging unrelated responsibilities into a catch-all file. AST-family mirroring preserves
[conceptual ownership](compiler.md#physical-layout), not redundant container layers. Test-only
module declarations do not turn a production leaf into a production facade; they are governed by the
dedicated test-layout rules.

Concrete source-layout requirements belong in the owning crate's scoped instructions:

- [AST layout](../../crates/typhon-ast/AGENTS.md#required-source-layout).
- [Parser layout](../../crates/typhon-parser/AGENTS.md#required-source-layout).
- [SSA layout](../../crates/typhon-mir-optimizer/AGENTS.md#required-ssa-layout).

The library-root versus non-root export policy is defined in
[Rust conventions](rust.md#module-export-and-import-conventions). Changes to compiler-family
organization or public APIs require explicit scope and review.

## Working with Existing Layouts

Scoped instructions describe the required shape. If a focused change encounters a pre-existing
deviation, identify it without expanding the change into an unrelated refactor.

Preserve unrelated layout and public import paths while implementing the requested change. Do not
introduce new violations or silently waive existing ones. Keep structural remediation separately
scoped and tested, including affected consumers. If the requested work cannot fit the agreed scope
without a structural or public-API change, ask for scope approval before proceeding.

## File Length

This policy is threshold-based:

- At **501–999 lines**, recommend a cohesion review. The warning alone is not a reason to split.
- At **1,000 or more lines**, the file violates the blocking length policy.

These file thresholds are distinct from Clippy's configured 200-line function threshold. A split
must preserve cohesive responsibilities and the agreed module/API boundaries. Use the
[responsibility and test-extraction rules](#physical-module-depth), not another nested production
facade, when resolving a length violation.

## Declaration and Callable Groups

After module declarations, imports, attributes, and macros, group declarations in this order:

1. Constants and statics.
2. Traits.
3. Enum clusters, including their adjacent implementations.
4. Struct clusters, including their adjacent implementations.
5. Type aliases and unions.
6. Callables.

Within callables, group ordinary functions, fixtures, ordinary tests, then parameterized tests. Do
not combine incompatible callable roles on one function. Keep inline test modules at the end of
their owning source file.

Alphabetize declarations within their existing kind or callable-role group using ASCII
case-insensitive names. Apply the same policy within contiguous constant/static runs. Do not
interleave groups merely to obtain a single global alphabetical list.

Keep enum variants and match arms alphabetized when semantic ordering does not matter. Do not
reorder overlapping match patterns or otherwise change behavior for style.

## Implementation Blocks and Methods

- Keep implementation blocks adjacent to the local type, trait, or local type argument they belong
  to; do not collect implementations in a distant catch-all section.
- Place a type's inherent implementation before its trait implementations, then alphabetize the
  trait implementations.
- Use one inherent implementation block per type and one implementation block per trait/type pair.
- Within each semantic role, put constructors first, instance methods second, and other associated
  functions last. Alphabetize within each subgroup. Classify constructors by their return type, not
  by a hard-coded function name such as `new`.

Clippy checks selected item kinds. Tydi additionally checks callable roles, implementation clusters,
and method ordering. Its constructor classification uses the written return type, not compiler type
inference.

## Imports, Lifetimes, and Construction

- Import types and traits directly from their defining public paths. Write `use std::path::PathBuf;`
  and refer to `PathBuf`, not `path::PathBuf`. Prefer aliases such as
  `use std::io::Error as IoError;` for name collisions. A trait used only for method resolution may
  use `as _`.
- For explicit dependency markers, import the [shared macro](../../crates/typhon-macros/README.md)
  with `use typhon_macros::unused_deps;` and write `unused_deps![criterion, insta];` instead of
  anonymous crate imports. Keep conditional guards on each invocation. If the macro is only
  available in test builds, gate the import too. Let rustfmt wrap the list.
- Import the source module for free functions: `use std::fs;` followed by
  `fs::read_to_string(path)`. Apply these conventions to standard-library, external and workspace
  imports. Clippy limits absolute paths but does not distinguish all of these cases. Review the rest
  manually.
- Use descriptive declared lifetime parameter names, not single-character names. The special
  lifetimes `'static` and `'_` are not declared lifetime parameters.
- Use `vec![]` rather than `Vec::new()` for empty vectors, including qualified and explicitly
  generic forms. Preserve required type information with annotations or context.
- Follow the existing
  [external import and export rules](rust.md#module-export-and-import-conventions) rather than
  inventing compatibility facades during a layout-only change.

## Statement-Group Whitespace

- Group consecutive `let` bindings regardless of line count, including `let ... else`. Separate the
  group from other operations with one blank line. An intervening comment interrupts the group.
- Separate control-flow statements, return-like statements, and trailing return-value expressions
  where appropriate. A sole statement in a block does not need artificial padding.
- Keep consecutive test assertions together.
- Preserve comment attachment and line endings when making whitespace-only corrections.

Run `just format::rust` to apply pinned rustfmt followed by tydi. Review any gaps that tydi cannot
safely correct; `just format::rust --check` checks both steps without writing.

Use guard clauses to keep the successful execution path at the lowest practical indentation. Do not
change evaluation order, scope, or error behavior merely to satisfy a whitespace convention.
