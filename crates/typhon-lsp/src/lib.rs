//! Typhon Language Server Protocol implementation.
//!
//! This crate provides a Language Server Protocol (LSP) implementation for the
//! Typhon programming language. It uses the tower-lsp framework for implementing
//! the LSP protocol and integrates with the Typhon compiler for language analysis.

pub mod server;

mod capabilities;
mod document;
mod handlers;
mod utils;

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
