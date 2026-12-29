# Documentation Conventions

This document outlines the documentation conventions for the Typhon project.

Use this document for Markdown files, README files, contribution docs, language docs, architecture
docs, plans, and any other tracked documentation.

## Repository Configuration

Documentation formatting is defined in:

- [`.markdownlint-cli2.yaml`](../../.markdownlint-cli2.yaml) defines the project's Markdown lint
  rules and Git ignore settings
- [`.editorconfig`](../../.editorconfig) sets UTF-8, LF endings, two-space default indentation,
  trailing-whitespace trimming, and a 100-character default line length
- [`.prettierrc.toml`](../../.prettierrc.toml) uses a 100-character print width, two-space tabs,
  prose wrapping, double quotes, and trailing commas where supported

When these files conflict with generalized guidance, repository configuration wins.

## Markdown Formatting Rules

Follow these rules in all tracked Markdown:

- Use ATX headings with `#` markers
- Keep heading hierarchy logical and do not skip heading levels
- Surround headings, lists, fenced code blocks, and tables with blank lines
- Use hyphen markers for unordered lists
- Use two spaces for nested list indentation
- Use fenced code blocks with backticks
- Add a language identifier to every fenced code block
- Use `text` for plain text, terminal output, or ASCII trees
- Use `mermaid` for Mermaid diagrams
- Align table delimiters vertically
- Use descriptive link text and relative paths for internal links
- Avoid line-number links unless necessary; if necessary, use GitHub-style `#L<number>` fragments
- Keep lines near 100 characters except tables, long links, and code blocks

## Documentation Quality

Write documentation for contributors who need durable project context:

- Start with purpose and scope before detailed rules
- Explain rationale when a rule prevents common project mistakes
- Keep examples complete and runnable or clearly illustrative
- Define acronyms on first use when the audience may not know them
- Use consistent names for crates, compiler stages, commands, and document families
- Prefer durable links to tracked documentation over links to temporary planning notes
- Deduplicate cross-cutting guidance by linking to conventions or architecture docs
- Prefer one sentence per line when it improves reviewability without harming readability

## Accessibility

Make documentation understandable in rendered form and through assistive technology:

- Use descriptive alt text for images
- Include table headers for data tables
- Avoid using color, emoji, or visual layout as the only way to convey meaning
- Keep link text meaningful without relying on surrounding prose
- Keep headings descriptive and hierarchical so screen readers can navigate sections

## Local README Files

Every workspace crate must have a `README.md`. Begin with a concise summary of its purpose and place
in the compiler or toolchain, then explain its important concepts, data types, behavior, or APIs at
a high level. For example, an AST crate should explain the node families it defines and what they
represent, rather than list every source file.

Local README files describe the implementation that exists, not the structure it should have. Keep
them useful to contributors and API consumers without duplicating every global convention.

Use local README files for:

- Directory or crate ownership
- Local invariants and boundaries
- Public APIs and usage examples
- Local testing strategy and fixtures when specific to the directory
- Links to broader conventions and architecture documents

Avoid file-by-file module inventories and directory trees unless they explain a non-obvious design
that readers need to understand. Prefer a short account of responsibilities and behavior, with
selective source links where useful. Update factual descriptions alongside implementation changes.

Required crate layouts and agent-specific working instructions belong in applicable scoped
`AGENTS.md` files. Shared coding and architecture policies remain in their focused convention or
architecture documents; link to them rather than copying them into every instruction file. Keep task
sequencing and acceptance checklists in plans, not READMEs.

Write agent instructions as enduring policies: describe the required shape, ownership boundaries,
and working rules directly. Directory moves, cleanup steps, and other one-off corrective tasks
belong in plans, not agent instructions.

Do not use local README files for broad copies of Rust style, Git workflow, Markdown formatting, or
validation rules. Link to the relevant document in [`docs/conventions/`](./) instead.

## Roadmaps and Execution Plans

The project roadmap records the full project scope, feature inventory, and implementation status.
Preserve feature areas and individual entries when correcting statuses, including work beyond the
initial release.

MVP execution steps, sequencing, and acceptance checklists belong in ignored local planning files,
not tracked documentation. Feature descriptions and status inventories are not execution schedules.

## Frontmatter

Use frontmatter only when it improves indexing, publishing, or consistency for a specific document
family. Do not add frontmatter to established documents merely for uniformity.

Do not add frontmatter to root instruction files, language specifications, historical decision
records, or local README files unless the document family explicitly adopts it.

## Placeholder and TODO Policy

Write complete documentation. Do not leave placeholder sections, placeholder comments, or incomplete
examples.

TODOs are allowed only for explicitly blocked future work. Acceptable blockers include external
dependencies, upstream changes, infrastructure limitations, business decisions, or intentionally
deferred follow-up with clear scope.

Documentation TODOs should include:

- Date
- Blocker or issue reference
- Owner or contact when practical
- Expected follow-up

Use this shape when a TODO is unavoidable:

```markdown
<!-- TODO(2026-08-15): Document the deployed endpoint once API behavior is stable.
     Blocked by TY-123. Contact: compiler-tools maintainers. -->
```

Test-double terminology follows the scoped
[Rust test naming rule](rust-testing.md#test-double-terminology), not a blanket prose ban. This does
not relax confidentiality, fixture redaction, or explicit prohibited-identifier requirements.

## Rust Code Documentation

Document public Rust modules, types, traits, functions, and important public fields with Rustdoc.

Use Markdown heading level 2 inside Rustdoc for standard sections. For example, parser API
documentation can use these sections:

```rust
/// Parses a Typhon module.
///
/// ## Errors
///
/// Returns an error when the input cannot be parsed as a valid module.
///
/// ## Panics
///
/// Panics only if internal parser invariants are violated.
```

Rustdoc requirements:

- Include `## Errors` for every public function or method that returns `Result`
- Include `## Panics` for every public function or method that can panic
- Use `## Errors` and `## Panics`, not `# Errors` or `# Panics`
- Keep examples complete enough to compile or clearly mark hidden setup with Rustdoc `#` lines
- Prefer links to public types when documenting crate APIs

## Links

Use links as navigation, not decoration:

- Link the first mention of a durable document in a section
- Prefer relative paths
- Do not link to generated build artifacts
- Link to tracked project documentation for standing rules and design decisions
- After moving or renaming documents, update all links in the same change

## Validation

Use the smallest useful validation while iterating:

```shell
prettier --check <file>
markdownlint-cli2 <file>
```

Pass every changed or newly created Markdown file explicitly, including untracked additions intended
for the change. Check that each path was processed; a tool's ignore rules can exclude an explicit
path. Do not scan unrelated local-only files to compensate for an incomplete inventory.

For broad documentation changes, also check tracked Markdown from the workspace root:

```shell
git ls-files -z -- '*.md' | xargs -0 prettier --check
git ls-files -z -- '*.md' | xargs -0 markdownlint-cli2
```

These tracked-file scans do not include untracked additions and are not a substitute for the
explicit changed/new-file checks above.

For broad documentation changes, also check file inventories and local links, including heading
anchors. Verify that every referenced path exists.
