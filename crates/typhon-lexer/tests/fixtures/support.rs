//! Test fixtures and utilities for the typhon-lexer test suite.
//!
//! The fixtures are organised into three concerns matching the
//! [`typhon-mir-optimizer/tests/fixtures/`] layout:
//!
//! - [`lexers`]: `#[rstest::fixture]` constructors for [`Lexer`] instances.
//! - [`runners`]: providers that drive a [`Lexer`] to completion and surface the resulting tokens,
//!   errors, and warnings.
//! - [`sources`]: canned Typhon source snippets used by multiple test files.
//!
//! Each test root includes this routing module with
//! `#[path = "fixtures/support.rs"] mod fixtures;`. Keeping shared support below
//! `tests/fixtures/` prevents Cargo from discovering it as a separate test target.
//!
//! [`typhon-mir-optimizer/tests/fixtures/`]: ../../../typhon-mir-optimizer/tests/fixtures/
//! [`Lexer`]: typhon_lexer::lexer::Lexer

#![allow(dead_code, reason = "each integration test uses only part of the shared fixture support")]
#![allow(
    unreachable_pub,
    reason = "shared support is reexported within private integration-test crates"
)]
#![allow(
    unused_imports,
    reason = "each integration test imports only the fixture helpers it needs"
)]

#[path = "lexers.rs"]
mod lexers;
#[path = "runners.rs"]
mod runners;
#[path = "sources.rs"]
mod sources;

pub use lexers::lexer;
pub use runners::{
    DiagnosticsFixture,
    KindsFixture,
    TokenSelection,
    TokensFixture,
    diagnostics,
    kinds,
    token,
    tokens,
};
pub use sources::{
    EOF_TERMINATED_DEDENT,
    EXPLICIT_BACKSLASH_CONTINUATION,
    IF_TRUE_PASS,
    IMPLICIT_BRACKET_CONTINUATION,
    IMPLICIT_STRING_CONCAT,
    NESTED_INDENT,
};
use typhon_macros::unused_deps;

unused_deps![logos, rustc_hash, thiserror];
