# Typhon Documentation

This directory contains documentation for the Typhon programming language, its compiler, and tools.

## Documentation Structure

- [`language/`](language/): language specification and grammar
- [`cli/SPEC.md`](cli/SPEC.md): proposed command-line interface; see the
  [CLI README](../crates/typhon/README.md) for current behavior
- [`architecture/`](architecture/): compiler architecture, crate boundaries, and testing strategy
- [`conventions/`](conventions/): shared project conventions for contributors
- [`tldr/`](tldr/): Typhon language decision records
- [`images/`](images/): tracked documentation images and branding assets

## Main Documents

- [Language Specification](language/SPECIFICATION.md): language semantics and behavior
- [Grammar](language/GRAMMAR.md): syntax and grammar notation
- [Architecture Overview](architecture/README.md): architecture documentation index
- [Compiler Stage Boundaries](architecture/compiler-stage-boundaries.md): crate ownership and
  dependency direction
- [Compiler Testing Architecture](architecture/compiler-testing.md): stage-isolated compiler testing
  rules
- [Tydi](../tools/tydi/README.md): workspace Rust formatting, lint rules, and configuration

## Conventions

- Markdown, READMEs, and Rustdoc: [Documentation](conventions/documentation.md)
- Architecture and workflow diagrams: [Diagrams](conventions/diagrams.md)
- Justfile and `.just/` recipes: [Just](conventions/just.md)
- Shell scripts: [Shell](conventions/shell.md)
- Cargo manifests and other TOML files: [TOML](conventions/toml.md)
- GitHub workflows, Dependabot, and other YAML files: [YAML](conventions/yaml.md)
- Rust source and workspace policy: [Rust](conventions/rust.md)
- Modules, declarations, and imports: [Rust structure and layout](conventions/rust-structure.md)
- Test placement and fixture providers: [Rust tests and fixtures](conventions/rust-testing.md)
- AST families and generic stage traits: [Compiler source conventions](conventions/compiler.md)
- Branches, commits, and pull requests: [Version control](conventions/version-control.md)

## Contributing to Documentation

When adding new documentation:

1. Place documents in the appropriate subdirectory
2. Use clear, descriptive file names
3. Include diagrams when they clarify architecture or workflows
4. Link related documents to create a cohesive documentation structure
5. Follow [documentation conventions](conventions/documentation.md)
