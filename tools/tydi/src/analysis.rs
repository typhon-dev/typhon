//! Route workspace analysis while keeping rule implementations private.

mod declarations;
mod engine;
mod fixtures;
mod implementations;
mod imports;
mod manifests;
mod modules;
mod patterns;
mod source;
mod spacing;
mod thought_groups;

pub use engine::{Request, analyze};
