//! Constant Folding Pass
//!
//! This pass evaluates constant expressions at compile time and replaces them with their
//! computed values. This reduces runtime computation and enables further optimizations
//! like dead code elimination.
use std::cmp::Ordering;

use indexmap::IndexMap;
use typhon_mir::function::MirFunction;
use typhon_mir::instr::{BinOpKind, MirConst, MirInstr, MirOp, UnOpKind, ValueId};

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

        // Storage order need not place a dominating block before its uses.
        for instr in func.blocks.iter().flat_map(|block| &block.instrs) {
            if let (Some(id), MirOp::Const(value)) = (instr.result(), instr.op()) {
                drop(self.constants.insert(id, value.clone()));
            }
        }

        let mut changed = true;

        // Iterate until no more changes (fixed-point)
        while changed {
            changed = false;

            for instr in func.blocks.iter_mut().flat_map(|block| &mut block.instrs) {
                changed |= self.fold_instruction(instr);
            }
        }

        self.fold_count
    }

    /// Get the number of constants folded in the last run.
    #[must_use]
    pub const fn fold_count(&self) -> usize {
        self.fold_count
    }

    /// Replace a foldable operation without changing its result identity.
    fn fold_instruction(&mut self, instr: &mut MirInstr) -> bool {
        let Some(id) = instr.result() else {
            return false;
        };
        let Some(value) = self.try_fold_instruction(instr.op()) else {
            return false;
        };

        *instr = MirInstr::value(id, MirOp::Const(value.clone()));
        drop(self.constants.insert(id, value));
        self.fold_count += 1;

        true
    }

    /// Attempt to fold a single operation using known operand values.
    fn try_fold_instruction(&self, operation: &MirOp) -> Option<MirConst> {
        match operation {
            MirOp::BinOp { op, lhs, rhs, .. } => {
                Self::fold_binop(*op, self.constants.get(lhs)?, self.constants.get(rhs)?)
            }
            MirOp::UnOp { op, operand, .. } => Self::fold_unop(*op, self.constants.get(operand)?),
            MirOp::Phi { incoming, .. } => {
                let first = self.constants.get(&incoming.first()?.1)?;

                incoming
                    .iter()
                    .all(|(_, id)| {
                        self.constants.get(id).is_some_and(|value| constants_equal(value, first))
                    })
                    .then(|| first.clone())
            }
            _ => None,
        }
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
            // Folding visits even untaken branches. Leave unrepresentable results in MIR.
            BinOpKind::Add => lhs.checked_add(rhs).map(MirConst::Int),
            BinOpKind::Sub => lhs.checked_sub(rhs).map(MirConst::Int),
            BinOpKind::Mul => lhs.checked_mul(rhs).map(MirConst::Int),
            BinOpKind::Div => lhs.checked_div(rhs).map(MirConst::Int),
            BinOpKind::FloorDiv => lhs.checked_div_euclid(rhs).map(MirConst::Int),
            BinOpKind::Mod => lhs.checked_rem_euclid(rhs).map(MirConst::Int),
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
            (UnOpKind::Neg, MirConst::Int(val)) => val.checked_neg().map(MirConst::Int),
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
    #[case::add(BinOpKind::Add, i64::MAX, 1)]
    #[case::subtract(BinOpKind::Sub, 0, i64::MIN)]
    #[case::multiply(BinOpKind::Mul, i64::MIN, -1)]
    #[case::divide(BinOpKind::Div, i64::MIN, -1)]
    #[case::floor_divide(BinOpKind::FloorDiv, i64::MIN, -1)]
    #[case::remainder(BinOpKind::Mod, i64::MIN, -1)]
    #[case::zero_divisor(BinOpKind::Div, 1, 0)]
    #[case::zero_floor_divisor(BinOpKind::FloorDiv, 1, 0)]
    #[case::zero_modulus(BinOpKind::Mod, 1, 0)]
    fn invalid_integer_arithmetic_remains_unfolded(
        #[case] op: BinOpKind,
        #[case] lhs: i64,
        #[case] rhs: i64,
    ) {
        assert!(ConstantFolder::fold_int_binop(op, lhs, rhs).is_none());
    }

    #[rstest::rstest]
    #[case::minimum(i64::MIN, None)]
    #[case::adjacent(i64::MIN + 1, Some(i64::MAX))]
    #[case::zero(0, Some(0))]
    fn negates_representable_integers(#[case] value: i64, #[case] expected: Option<i64>) {
        let folded = ConstantFolder::fold_unop(UnOpKind::Neg, &MirConst::Int(value));

        assert_eq!(
            folded.map(|constant| match constant {
                MirConst::Int(result) => result,
                other => panic!("expected integer, got {other:?}"),
            }),
            expected
        );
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
