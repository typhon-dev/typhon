//! Shared parser and source fixtures for integration-test targets.

#[path = "parsers.rs"]
mod parsers;
#[path = "renderers.rs"]
mod renderers;
#[path = "sources.rs"]
mod sources;

pub use parsers::parser;
pub use renderers::{SnapshotRendererFixture, snapshot_renderer};
pub use sources::{ParserSourceFixture, parser_source};
