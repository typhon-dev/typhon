# Typhon Documentation

This directory contains documentation for the Typhon programming language, its compiler, and tools.

## Documentation Structure

- [`language/`](language/): language specification and grammar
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

## Conventions

- [Version control](conventions/version-control.md)
- [Documentation](conventions/documentation.md)
- [Diagrams](conventions/diagrams.md)
- [Rust](conventions/rust.md)
- [Rust structure and layout](conventions/rust-structure.md)
- [Rust tests and fixtures](conventions/rust-testing.md)
- [Compiler source conventions](conventions/compiler.md)
- [Shell](conventions/shell.md)
- [TOML](conventions/toml.md)
- [YAML](conventions/yaml.md)

## Contributing to Documentation

When adding new documentation:

1. Place documents in the appropriate subdirectory
2. Use clear, descriptive file names
3. Include diagrams when they clarify architecture or workflows
4. Link related documents to create a cohesive documentation structure
5. Follow [documentation conventions](conventions/documentation.md)
