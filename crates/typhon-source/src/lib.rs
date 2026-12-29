//! Source file handling and position tracking for the Typhon programming language.
//!
//! This crate provides the fundamental types and utilities for working with source code
//! in the Typhon compiler pipeline. It handles source file representation, content access,
//! and precise location tracking through spans and positions.
//!
//! The [`types`] module provides the source model:
//!
//! - [`types::SourceManager`] manages source files and their content.
//! - [`types::Position`] and [`types::Span`] identify source locations and ranges.
//!
//! Together, these types form the foundation for source code representation used
//! throughout the compiler, enabling precise error reporting and diagnostics.

pub mod types;
