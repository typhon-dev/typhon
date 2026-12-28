//! Lint and format authored Rust 2024 sources in the Typhon workspace.

pub mod analysis;
pub mod config;
pub mod policy;
pub mod report;
pub mod rules;
pub mod workspace;

use typhon_macros::unused_deps;

unused_deps![clap, serde_json];

#[cfg(test)]
unused_deps![criterion, insta, proptest, rstest];
