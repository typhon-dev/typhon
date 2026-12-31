# typhon-source

Source file handling and position tracking for the Typhon programming language.

This crate provides utilities for managing source files, tracking positions, and handling source
code spans for error reporting and diagnostics.

`Source` and `SourceFile` recognize LF, CRLF and CR without rewriting the input. Positions use
one-based lines and byte columns. `line_at_position` excludes the line ending, while span offsets
refer to the original bytes.
