# typhon-stdlib

Standard library for the Typhon programming language.

This crate provides the built-in functions, types, and modules that form the standard library
available to all Typhon programs.

## Library API

Use the owning modules for public APIs, including `typhon_stdlib::version::VERSION` for version
metadata and `typhon_stdlib::errors::Result` for the standard-library result alias. Built-in
printing and input prompts write to standard output, not to the logging system.
