//! Read-only checks of authored Rust 2024 sources in the Typhon workspace.

pub mod analysis;
pub mod config;
pub mod report;
pub mod rules;
pub mod workspace;

use clap as _;
#[cfg(test)]
use tempfile as _;
