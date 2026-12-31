//! Track which operand types can reach each outcome of a logical expression.

use rustc_hash::FxHashMap;
use typhon_ast::ast::Ast;
use typhon_ast::expressions::{
    BinaryOpExpr,
    BinaryOpKind,
    GroupingExpr,
    LiteralExpr,
    LiteralValue,
};
use typhon_ast::node::NodeId;

use crate::types::Type;

/// In `flag and x or y`, `flag` can be tested but can never be the final result.
#[derive(Clone, Debug)]
pub(super) struct Outcomes {
    falsy: Option<Type>,
    truthy: Option<Type>,
    pub(super) ty: Type,
}

impl Outcomes {
    pub(super) fn operand(
        ast: &Ast,
        cache: &FxHashMap<NodeId, Self>,
        id: NodeId,
        ty: Type,
    ) -> Self {
        let mut inner = id;

        while let Ok(group) = ast.get_as::<GroupingExpr>(inner) {
            inner = group.expression;
        }

        if let Some(outcome) = cache.get(&inner) {
            return outcome.clone();
        }

        let truth = literal_truthiness(ast, inner);

        Self {
            falsy: (truth != Some(true)).then(|| ty.clone()),
            truthy: if truth == Some(false) { None } else { truthy_type(&ty) },
            ty,
        }
    }

    pub(super) fn select(self, op: BinaryOpKind, right: Self) -> Self {
        let (stop, proceed) = if op == BinaryOpKind::And {
            (self.falsy, self.truthy)
        } else {
            (self.truthy, self.falsy)
        };
        let Some(selected) = stop else { return right };

        if proceed.is_none() {
            return Self {
                falsy: (op == BinaryOpKind::And).then(|| selected.clone()),
                truthy: (op == BinaryOpKind::Or).then(|| selected.clone()),
                ty: selected,
            };
        }

        let ty = Type::alternatives(selected.clone(), right.ty);
        let extend = |other: Option<Type>| match other {
            Some(other) => Type::alternatives(selected, other),
            None => selected,
        };

        if op == BinaryOpKind::And {
            Self { falsy: Some(extend(right.falsy)), truthy: right.truthy, ty }
        } else {
            Self { falsy: right.falsy, truthy: Some(extend(right.truthy)), ty }
        }
    }
}

/// Returns the Python truth value of a literal, or `None` if it cannot be determined.
///
/// Follow parentheses and constant short-circuit paths only. Never discard a dynamic
/// truth test, even when the eventual result is known. Both operands still need checking.
#[must_use]
pub fn literal_truthiness(ast: &Ast, node_id: NodeId) -> Option<bool> {
    let mut inner = node_id;

    loop {
        if let Ok(group) = ast.get_as::<GroupingExpr>(inner) {
            inner = group.expression;
        } else if let Ok(binary) = ast.get_as::<BinaryOpExpr>(inner)
            && matches!(binary.op, BinaryOpKind::And | BinaryOpKind::Or)
        {
            let truthy = literal_truthiness(ast, binary.left)?;

            if truthy != (binary.op == BinaryOpKind::And) {
                return Some(truthy);
            }

            inner = binary.right;
        } else {
            break;
        }
    }

    let literal = ast.get_as::<LiteralExpr>(inner).ok()?;

    Some(match &literal.kind {
        LiteralValue::Bool(value) => *value,
        LiteralValue::Bytes(value) => !value.is_empty(),
        LiteralValue::Ellipsis => true,
        LiteralValue::Float(value) => *value != 0.0,
        LiteralValue::Int(value) => *value != 0,
        LiteralValue::None => false,
        LiteralValue::String(symbol) => !ast.resolve(*symbol)?.is_empty(),
    })
}

/// `None` can survive `and` but is never selected by the truthy edge of `or`.
fn truthy_type(ty: &Type) -> Option<Type> {
    match ty {
        Type::None => None,
        Type::Optional(inner) => truthy_type(inner),
        Type::Union(members) => members.iter().filter_map(truthy_type).reduce(Type::alternatives),
        _ => Some(ty.clone()),
    }
}
