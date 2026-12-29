//! MIR optimization passes for the Typhon compiler.
//!
//! This crate transforms raw MIR from `typhon-mir-builder` into optimized SSA-form MIR
//! for code generation, achieving significant performance improvements through dataflow
//! analysis and optimization passes.
pub mod analysis;

pub mod config;

pub mod error;

pub mod optimization;

pub mod pass_manager;

pub mod passes;

pub mod validation;

#[cfg(test)]
mod fixtures;
