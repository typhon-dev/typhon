//! Route workspace analysis while keeping rule implementations private.

mod contracts;
mod declarations;
mod edits;
mod engine;
mod features;
mod fixtures;
mod implementations;
mod imports;
mod manifests;
mod modules;
mod patterns;
mod setup;
mod source;
mod spacing;
mod thought_groups;
mod writer;

pub use engine::{Request, analyze, format};
