//! Error types for MIR optimization.
use thiserror::Error;
use typhon_mir::instr::{BasicBlockId, ValueId};

/// Errors that can occur during MIR optimization.
#[derive(Debug, Error)]
pub enum OptimizerError {
    /// Analysis pass failed.
    #[error("Analysis failed: {0}")]
    AnalysisFailed(String),
    /// Control flow graph is malformed.
    #[error("CFG malformed: {0}")]
    CfgMalformed(String),
    /// Invalid block reference.
    #[error("Invalid block reference: {0:?}")]
    InvalidBlock(BasicBlockId),
    /// Invalid value reference.
    #[error("Invalid value reference: {0:?}")]
    InvalidValue(ValueId),
    /// SSA property violated.
    #[error("SSA violation: {0}")]
    SsaViolation(String),
}

/// Result type for optimizer operations.
pub type OptimizerResult<T> = Result<T, OptimizerError>;

#[cfg(test)]
mod tests {
    use typhon_mir::instr::{BasicBlockId, ValueId};

    use super::OptimizerError;

    #[rstest::rstest]
    #[case::block(
        OptimizerError::InvalidBlock(BasicBlockId(7)),
        "Invalid block reference: BasicBlockID(7)"
    )]
    #[case::value(OptimizerError::InvalidValue(ValueId(8)), "Invalid value reference: ValueID(8)")]
    fn preserves_reference_labels(#[case] error: OptimizerError, #[case] expected: &str) {
        assert_eq!(error.to_string(), expected);
    }
}
