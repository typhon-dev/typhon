//! Function-local value checks that do not require SSA form or block storage order.

use std::{error, fmt};

use rustc_hash::FxHashMap;

use crate::block::BasicBlock;
use crate::instr::ValueId;

/// An invalid value definition or reference in a MIR function.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueError {
    /// Two instructions define the same result.
    Duplicate(ValueId),
    /// An operation or terminator uses a value without a definition.
    Missing(ValueId),
}

impl fmt::Display for ValueError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(id) => write!(formatter, "Duplicate value definition: {id:?}"),
            Self::Missing(id) => write!(formatter, "Value not found: {id:?}"),
        }
    }
}

impl error::Error for ValueError {}

/// Check that each referenced ID has exactly one definition in the function.
///
/// Returns the block index of each definition in this slice. Rebuild the index after moving
/// instructions or blocks; only the value IDs themselves are stable.
///
/// Collect definitions first: storage order need not match execution order. This does not
/// establish dominance, validate phi edges, or check types.
///
/// ## Errors
///
/// Returns the first duplicate definition, or the first operand without a definition.
pub fn validate_values(blocks: &[BasicBlock]) -> Result<FxHashMap<ValueId, usize>, ValueError> {
    let mut definitions = FxHashMap::default();

    for (index, block) in blocks.iter().enumerate() {
        for instr in &block.instrs {
            if let Some(id) = instr.result()
                && definitions.insert(id, index).is_some()
            {
                return Err(ValueError::Duplicate(id));
            }
        }
    }

    for block in blocks {
        let mut missing = None;
        let mut check = |id| {
            if missing.is_none() && !definitions.contains_key(&id) {
                missing = Some(id);
            }
        };

        for instr in &block.instrs {
            instr.op().for_each_operand(&mut check);
        }

        block.terminator.for_each_operand(check);

        if let Some(id) = missing {
            return Err(ValueError::Missing(id));
        }
    }

    Ok(definitions)
}
