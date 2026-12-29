//! MIR optimization passes for the Typhon compiler.
//!
//! The [`pass_manager::PassManager`] runs configured transformations on MIR supplied by the
//! caller. It does not invoke [`passes::construct_ssa`], which is incomplete. Optimized MIR
//! is not guaranteed to be in static single assignment (SSA) form.
pub mod analysis;

pub mod config;

pub mod error;

pub mod optimization;

pub mod pass_manager;

pub mod passes;

pub mod validation;

#[cfg(test)]
mod fixtures;
