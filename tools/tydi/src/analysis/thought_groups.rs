//! Classify adjacent statements once and apply independent, non-additive spacing constraints.

use std::collections;

use ra_ap_syntax::ast::{self, HasAttrs, HasName};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::imports;
use super::spacing::Gap;
use crate::report::Source;

#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    Assertion,
    Binding,
    Block,
    Break,
    Continue,
    Multiline,
    Other,
    Return,
    Tail,
}

impl Kind {
    const fn after(self) -> Option<&'static str> {
        match self {
            Self::Assertion => Some("thought_groups.blank_after_assert_group"),
            Self::Binding => Some("thought_groups.blank_after_binding_group"),
            Self::Block => Some("thought_groups.blank_after_block"),
            Self::Multiline => Some("thought_groups.blank_after_multiline_let"),
            _ => None,
        }
    }

    const fn before(self) -> Option<&'static str> {
        match self {
            Self::Assertion => Some("thought_groups.blank_before_assert_group"),
            Self::Binding => Some("thought_groups.blank_before_binding_group"),
            Self::Block => Some("thought_groups.blank_before_block"),
            Self::Break => Some("thought_groups.blank_before_break"),
            Self::Continue => Some("thought_groups.blank_before_continue"),
            Self::Multiline => Some("thought_groups.blank_before_multiline_let"),
            Self::Other => None,
            Self::Return => Some("thought_groups.blank_before_return"),
            Self::Tail => Some("thought_groups.blank_before_tail_expr"),
        }
    }
}

fn boundary(source: &mut Source<'_>, gap: &Gap, left: Kind, right: Kind) {
    match (left, right, gap.comment) {
        (Kind::Binding, Kind::Binding, false) => {
            gap.require(source, "thought_groups.group_consecutive_bindings", false);
        }
        (Kind::Assertion, Kind::Assertion, false) => {
            gap.require(source, "thought_groups.group_consecutive_asserts", false);
        }
        _ => {
            for id in left.after().into_iter().chain(right.before()) {
                gap.require(source, id, true);
            }
        }
    }
}

pub(super) fn check(
    source: &mut Source<'_>,
    block: &SyntaxNode,
    offset: usize,
    shadowed: &collections::BTreeSet<String>,
) {
    let mut previous: Option<(SyntaxNode, Kind)> = None;

    for node in block.children().filter(|n| n.kind() != SyntaxKind::ATTR) {
        let kind = classify(&node, shadowed);

        if let Some((left, before)) = &previous
            && let Some(gap) = Gap::between(source, left, &node, offset)
        {
            boundary(source, &gap, *before, kind);
        }

        previous = Some((node, kind));
    }
}

fn classify(node: &SyntaxNode, shadowed: &collections::BTreeSet<String>) -> Kind {
    if node.kind() == SyntaxKind::LET_STMT {
        return if node.text().contains_char('\n') { Kind::Multiline } else { Kind::Binding };
    }

    let tail = ast::Expr::can_cast(node.kind());

    let expression = if tail {
        ast::Expr::cast(node.clone())
    } else {
        ast::ExprStmt::cast(node.clone()).and_then(|stmt| stmt.expr())
    };

    let Some(expr) = expression else { return Kind::Other };

    match expr {
        ast::Expr::BreakExpr(_) => Kind::Break,
        ast::Expr::ContinueExpr(_) => Kind::Continue,
        ast::Expr::ReturnExpr(_) => Kind::Return,
        ast::Expr::MacroExpr(call) if test_assertion(&call, shadowed) => Kind::Assertion,
        ast::Expr::BlockExpr(_)
        | ast::Expr::IfExpr(_)
        | ast::Expr::ForExpr(_)
        | ast::Expr::LoopExpr(_)
        | ast::Expr::MatchExpr(_)
        | ast::Expr::WhileExpr(_) => Kind::Block,
        _ if tail => Kind::Tail,
        _ => Kind::Other,
    }
}

pub(super) fn shadowed_names(root: &SyntaxNode) -> collections::BTreeSet<String> {
    let mut shadowed = collections::BTreeSet::new();

    for node in root.descendants() {
        if let Some(name) = ast::MacroRules::cast(node.clone())
            .and_then(|item| item.name())
            .or_else(|| ast::MacroDef::cast(node.clone())?.name())
        {
            shadowed.insert(name.text().to_owned());
        } else if let Some(item) = ast::Use::cast(node) {
            shadowed.extend(imports::leaves(&item).into_iter().map(|import| import.alias));
        }
    }

    shadowed
}

fn test_assertion(expr: &ast::MacroExpr, shadowed: &collections::BTreeSet<String>) -> bool {
    let Some(path) = expr.macro_call().and_then(|call| call.path()) else { return false };
    let name = path.syntax().text().to_string();

    if shadowed.contains(&name)
        || !matches!(
            name.as_str(),
            "assert"
                | "assert_eq"
                | "assert_ne"
                | "debug_assert"
                | "debug_assert_eq"
                | "debug_assert_ne"
        )
    {
        return false;
    }

    expr.syntax().ancestors().find_map(ast::Fn::cast).is_some_and(|function| {
        function.attrs().any(|attr| attr.as_simple_atom().as_deref() == Some("test"))
    })
}
