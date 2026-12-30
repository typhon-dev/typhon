//! Constant Folding Pass
//!
//! This pass evaluates constant expressions at compile time and replaces them with their
//! computed values. This reduces runtime computation and enables further optimizations
//! like dead code elimination.
use std::cmp::Ordering;

use indexmap::IndexMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BinOpKind, MirConst, MirInstr, UnOpKind, ValueId};

/// Result of attempting to fold a constant expression.
#[derive(Debug)]
enum FoldResult {
    /// Expression was folded to a constant.
    Folded(MirConst, ValueId),
    /// Expression cannot be folded.
    Unchanged,
}

/// Constant folding optimization pass.
///
/// This pass evaluates constant expressions at compile time, including:
///
/// - Arithmetic operations (`Add`, `Sub`, `Mul`, `Div`, `Mod`, `Pow`)
/// - Comparison operations (`Eq`, `Ne`, `Lt`, `Le`, `Gt`, `Ge`)
/// - Logical operations (`And`, `Or`, `Not`)
/// - Bitwise operations (`BitAnd`, `BitOr`, `BitXor`, `ShiftLeft`, `ShiftRight`)
/// - String concatenation
/// - Constant propagation through assignments
#[derive(Debug)]
pub struct ConstantFolder {
    /// Map of known constant values.
    constants: IndexMap<ValueId, MirConst>,
    /// Number of constants folded in this pass.
    fold_count: usize,
}

impl ConstantFolder {
    /// Create a new constant folder.
    #[must_use]
    pub fn new() -> Self {
        Self { constants: IndexMap::new(), fold_count: 0 }
    }

    /// Fold all constant expressions in the function.
    ///
    /// Returns the number of constants folded.
    pub fn fold_constants(&mut self, func: &mut MirFunction) -> usize {
        self.constants.clear();
        self.fold_count = 0;

        let mut value_counter = 0u32;
        let mut changed = true;

        // Iterate until no more changes (fixed-point)
        while changed {
            changed = false;

            for instr in func.blocks.iter_mut().flat_map(|block| &mut block.instrs) {
                let value_id = ValueId(value_counter);

                value_counter += 1;

                changed |= self.fold_instruction(instr, value_id);
            }
        }

        self.fold_count
    }

    /// Get the number of constants folded in the last run.
    #[must_use]
    pub const fn fold_count(&self) -> usize {
        self.fold_count
    }

    /// Fold one instruction, or record an existing constant, and report whether it changed.
    fn fold_instruction(&mut self, instr: &mut MirInstr, value_id: ValueId) -> bool {
        if let FoldResult::Folded(const_val, vid) = self.try_fold_instruction(instr, value_id) {
            *instr = MirInstr::Const(const_val.clone());
            drop(self.constants.insert(vid, const_val));
            self.fold_count += 1;

            return true;
        }

        if let MirInstr::Const(c) = instr {
            drop(self.constants.insert(value_id, c.clone()));
        }

        false
    }

    /// Attempt to fold a single instruction.
    fn try_fold_instruction(&self, instr: &MirInstr, result_id: ValueId) -> FoldResult {
        match instr {
            MirInstr::BinOp { op, lhs, rhs, .. } => {
                if let (Some(lhs_const), Some(rhs_const)) =
                    (self.constants.get(lhs), self.constants.get(rhs))
                    && let Some(result) = Self::fold_binop(*op, lhs_const, rhs_const)
                {
                    return FoldResult::Folded(result, result_id);
                }
            }
            MirInstr::UnOp { op, operand, .. } => {
                if let Some(operand_const) = self.constants.get(operand)
                    && let Some(result) = Self::fold_unop(*op, operand_const)
                {
                    return FoldResult::Folded(result, result_id);
                }
            }
            MirInstr::Phi { incoming, .. }
                // If all incoming values are the same constant, fold the phi
                if !incoming.is_empty() => {
                    let first_val = &incoming[0].1;

                    if let Some(first_const) = self.constants.get(first_val)
                        && incoming.iter().all(|(_, vid)| {
                            self.constants.get(vid).is_some_and(|c| constants_equal(c, first_const))
                        })
                    {
                        return FoldResult::Folded(first_const.clone(), result_id);
                    }
                }
            _ => {}
        }

        FoldResult::Unchanged
    }

    /// Fold a binary operation on constants.
    fn fold_binop(op: BinOpKind, lhs: &MirConst, rhs: &MirConst) -> Option<MirConst> {
        match (lhs, rhs) {
            (MirConst::Int(l), MirConst::Int(r)) => Self::fold_int_binop(op, *l, *r),
            (MirConst::Float(l), MirConst::Float(r)) => Self::fold_float_binop(op, *l, *r),
            (MirConst::Bool(l), MirConst::Bool(r)) => Self::fold_bool_binop(op, *l, *r),
            (MirConst::Str(l), MirConst::Str(r)) => Self::fold_str_binop(op, l, r),
            _ => None,
        }
    }

    /// Fold a boolean binary operation.
    const fn fold_bool_binop(op: BinOpKind, lhs: bool, rhs: bool) -> Option<MirConst> {
        match op {
            BinOpKind::And => Some(MirConst::Bool(lhs && rhs)),
            BinOpKind::Or => Some(MirConst::Bool(lhs || rhs)),
            BinOpKind::Eq => Some(MirConst::Bool(lhs == rhs)),
            BinOpKind::Ne => Some(MirConst::Bool(lhs != rhs)),
            _ => None,
        }
    }

    /// Fold a float binary operation.
    fn fold_float_binop(op: BinOpKind, lhs: f64, rhs: f64) -> Option<MirConst> {
        match op {
            BinOpKind::Add => Some(MirConst::Float(lhs + rhs)),
            BinOpKind::Sub => Some(MirConst::Float(lhs - rhs)),
            BinOpKind::Mul => Some(MirConst::Float(lhs * rhs)),
            BinOpKind::Div | BinOpKind::FloorDiv => Some(MirConst::Float(lhs / rhs)),
            BinOpKind::Mod => Some(MirConst::Float(lhs % rhs)),
            BinOpKind::Pow => Some(MirConst::Float(lhs.powf(rhs))),
            BinOpKind::Eq => Some(MirConst::Bool(lhs.partial_cmp(&rhs) == Some(Ordering::Equal))),
            BinOpKind::Ne => Some(MirConst::Bool(lhs.partial_cmp(&rhs) != Some(Ordering::Equal))),
            BinOpKind::Lt => Some(MirConst::Bool(lhs < rhs)),
            BinOpKind::Le => Some(MirConst::Bool(lhs <= rhs)),
            BinOpKind::Gt => Some(MirConst::Bool(lhs > rhs)),
            BinOpKind::Ge => Some(MirConst::Bool(lhs >= rhs)),
            _ => None,
        }
    }

    /// Fold an integer binary operation.
    fn fold_int_binop(op: BinOpKind, lhs: i64, rhs: i64) -> Option<MirConst> {
        match op {
            // Arithmetic
            BinOpKind::Add => Some(MirConst::Int(lhs.wrapping_add(rhs))),
            BinOpKind::Sub => Some(MirConst::Int(lhs.wrapping_sub(rhs))),
            BinOpKind::Mul => Some(MirConst::Int(lhs.wrapping_mul(rhs))),
            BinOpKind::Div => {
                if rhs == 0 {
                    None
                } else {
                    Some(MirConst::Int(lhs / rhs))
                }
            }
            BinOpKind::FloorDiv => {
                if rhs == 0 {
                    None
                } else {
                    Some(MirConst::Int(lhs.div_euclid(rhs)))
                }
            }
            BinOpKind::Mod => {
                if rhs == 0 {
                    None
                } else {
                    Some(MirConst::Int(lhs.rem_euclid(rhs)))
                }
            }
            BinOpKind::Pow => {
                if rhs < 0 {
                    None
                } else {
                    // Preserve the existing low-32-bit exponent semantics after the negative check.
                    // Rejecting large exponents instead requires a separately approved behavior
                    // change.
                    #[expect(
                        clippy::cast_possible_truncation,
                        clippy::cast_sign_loss,
                        reason = "Preserve existing nonnegative exponent narrowing during lint-only remediation; negative exponents are rejected above."
                    )]
                    let exponent = rhs as u32;

                    lhs.checked_pow(exponent).map(MirConst::Int)
                }
            }
            // Comparison
            BinOpKind::Eq => Some(MirConst::Bool(lhs == rhs)),
            BinOpKind::Ne => Some(MirConst::Bool(lhs != rhs)),
            BinOpKind::Lt => Some(MirConst::Bool(lhs < rhs)),
            BinOpKind::Le => Some(MirConst::Bool(lhs <= rhs)),
            BinOpKind::Gt => Some(MirConst::Bool(lhs > rhs)),
            BinOpKind::Ge => Some(MirConst::Bool(lhs >= rhs)),
            // Bitwise
            BinOpKind::BitAnd => Some(MirConst::Int(lhs & rhs)),
            BinOpKind::BitOr => Some(MirConst::Int(lhs | rhs)),
            BinOpKind::BitXor => Some(MirConst::Int(lhs ^ rhs)),
            BinOpKind::Shl => {
                if (0..64).contains(&rhs) {
                    Some(MirConst::Int(lhs << rhs))
                } else {
                    None
                }
            }
            BinOpKind::Shr => {
                if (0..64).contains(&rhs) {
                    Some(MirConst::Int(lhs >> rhs))
                } else {
                    None
                }
            }
            // Logical operations don't apply to integers
            BinOpKind::And | BinOpKind::Or => None,
        }
    }

    /// Fold a string binary operation.
    fn fold_str_binop(op: BinOpKind, lhs: &str, rhs: &str) -> Option<MirConst> {
        match op {
            BinOpKind::Add => Some(MirConst::Str(format!("{lhs}{rhs}"))),
            BinOpKind::Eq => Some(MirConst::Bool(lhs == rhs)),
            BinOpKind::Ne => Some(MirConst::Bool(lhs != rhs)),
            BinOpKind::Lt => Some(MirConst::Bool(lhs < rhs)),
            BinOpKind::Le => Some(MirConst::Bool(lhs <= rhs)),
            BinOpKind::Gt => Some(MirConst::Bool(lhs > rhs)),
            BinOpKind::Ge => Some(MirConst::Bool(lhs >= rhs)),
            _ => None,
        }
    }

    /// Fold a unary operation on a constant.
    fn fold_unop(op: UnOpKind, operand: &MirConst) -> Option<MirConst> {
        match (op, operand) {
            (UnOpKind::Neg, MirConst::Int(val)) => Some(MirConst::Int(-val)),
            (UnOpKind::Neg, MirConst::Float(val)) => Some(MirConst::Float(-val)),
            (UnOpKind::Not, MirConst::Bool(val)) => Some(MirConst::Bool(!val)),
            (UnOpKind::BitNot, MirConst::Int(val)) => Some(MirConst::Int(!val)),
            _ => None,
        }
    }
}

impl Default for ConstantFolder {
    fn default() -> Self {
        Self::new()
    }
}

/// Check if two constants are equal.
fn constants_equal(a: &MirConst, b: &MirConst) -> bool {
    match (a, b) {
        (MirConst::Int(a), MirConst::Int(b)) => a == b,
        // Exact IEEE equality preserves NaN and signed-zero behavior.
        (MirConst::Float(a), MirConst::Float(b)) => a.partial_cmp(b) == Some(Ordering::Equal),
        (MirConst::Bool(a), MirConst::Bool(b)) => a == b,
        (MirConst::Str(a), MirConst::Str(b)) => a == b,
        (MirConst::None, MirConst::None) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_existing_exponent_narrowing() {
        let folded = ConstantFolder::fold_int_binop(BinOpKind::Pow, 2, i64::from(u32::MAX) + 1);

        assert!(matches!(folded, Some(MirConst::Int(1))));
    }

    #[test]
    fn test_negative_exponent_remains_unfolded() {
        assert!(ConstantFolder::fold_int_binop(BinOpKind::Pow, 2, -1).is_none());
    }

    #[rstest::rstest]
    #[case::equal(1.0, 1.0, true)]
    #[case::different(1.0, 2.0, false)]
    #[case::signed_zero(0.0, -0.0, true)]
    #[case::nan_left(f64::NAN, 1.0, false)]
    #[case::nan_right(1.0, f64::NAN, false)]
    #[case::nan_both(f64::NAN, f64::NAN, false)]
    #[case::infinity(f64::INFINITY, f64::INFINITY, true)]
    fn test_exact_float_equality(#[case] lhs: f64, #[case] rhs: f64, #[case] equal: bool) {
        let equality = ConstantFolder::fold_float_binop(BinOpKind::Eq, lhs, rhs);
        let inequality = ConstantFolder::fold_float_binop(BinOpKind::Ne, lhs, rhs);

        assert!(matches!(equality, Some(MirConst::Bool(value)) if value == equal));
        assert!(matches!(inequality, Some(MirConst::Bool(value)) if value != equal));
        assert_eq!(constants_equal(&MirConst::Float(lhs), &MirConst::Float(rhs)), equal);
    }
}
