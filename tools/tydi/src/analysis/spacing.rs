//! Locate whitespace between siblings, outside comments, attributes and opaque token trees.

use std::ops;

use ra_ap_syntax::ast::{self, HasVisibility};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::declarations::compact;
use super::imports;
use crate::report::Source;
use crate::rules;

pub(super) struct Gap {
    pub(super) comment: bool,
    range: ops::Range<usize>,
}

impl Gap {
    pub(super) fn between(
        source: &Source<'_>,
        left: &SyntaxNode,
        right: &SyntaxNode,
        offset: usize,
    ) -> Option<Self> {
        let mut start = offset + usize::from(left.text_range().end());
        let mut comment = false;
        let mut token = left.last_token()?.next_token()?;

        // Same-line comments trail the previous node. The first standalone comment belongs
        // with the next node, even if the parser included it in that node's leading trivia.
        loop {
            let end = offset + usize::from(token.text_range().start());

            if token.kind() == SyntaxKind::COMMENT && source.text[start..end].contains('\n') {
                return Some(Self { comment: true, range: start..end });
            }

            if token.kind() == SyntaxKind::COMMENT {
                comment = true;
                start = offset + usize::from(token.text_range().end());
            } else if token.kind() != SyntaxKind::WHITESPACE {
                return (token.text_range().start() >= right.text_range().start())
                    .then_some(Self { comment, range: start..end });
            }

            token = token.next_token()?;
        }
    }

    pub(super) fn require(&self, source: &mut Source<'_>, id: &'static str, separate: bool) {
        let whitespace = &source.text[self.range.clone()];
        let breaks = whitespace.bytes().filter(|&b| b == b'\n').count();

        if !source.config.get(id).enabled || (if separate { breaks == 2 } else { breaks <= 1 }) {
            return;
        }

        let rule =
            rules::RULES.iter().find(|rule| rule.id == id).expect("registered spacing constraint");

        let at = self.range.end;

        source.emit(id, at..at, rule.message.into());
        source.preview(self.range.clone(), separate);
    }
}

pub(super) fn declarations(source: &mut Source<'_>, node: &SyntaxNode, offset: usize) {
    let mut previous = None;

    for item in node.children() {
        if !matches!(
            item.kind(),
            SyntaxKind::TYPE_ALIAS
                | SyntaxKind::STRUCT
                | SyntaxKind::ENUM
                | SyntaxKind::UNION
                | SyntaxKind::TRAIT
                | SyntaxKind::IMPL
                | SyntaxKind::FN
        ) {
            previous = None;

            continue;
        }

        if let Some(left) = &previous
            && let Some(gap) = Gap::between(source, left, &item, offset)
        {
            gap.require(source, "spacing.declaration_spacing", true);
        }

        previous = Some(item);
    }
}

fn group(item: &SyntaxNode) -> Option<String> {
    let attrs = item
        .children()
        .filter_map(ast::Attr::cast)
        .map(|attr| compact(attr.syntax()))
        .collect::<Vec<_>>();

    if attrs.iter().any(|attr| attr.starts_with("#[macro_use") || attr.contains("rustfmt::skip")) {
        return None;
    }

    if let Some(module) = ast::Module::cast(item.clone()) {
        module.semicolon_token()?;

        return Some(if attrs.is_empty() {
            module.visibility().map_or_else(String::new, |v| compact(v.syntax()))
        } else {
            "attributed".into()
        });
    }

    let import = ast::Use::cast(item.clone())?;
    let visibility = import.visibility().map(|v| compact(v.syntax()));
    let leaves = imports::leaves(&import);
    let marker = leaves.len() == 1 && leaves[0].alias == "_" && !leaves[0].path.contains("::");

    (marker || !attrs.is_empty()).then(|| format!("{visibility:?}:{attrs:?}:{marker}"))
}

pub(super) fn groups(source: &mut Source<'_>, scope: &SyntaxNode, offset: usize) {
    let items: Vec<_> = scope.children().map(|node| (node.clone(), group(&node))).collect();

    for (index, pair) in items.windows(2).enumerate() {
        let [(left, a), (right, b)] = pair else { continue };

        if left.kind() != right.kind() || a == b {
            continue;
        }

        let id = match left.kind() {
            SyntaxKind::MODULE if a.is_some() && b.is_some() => "spacing.module_groups",
            SyntaxKind::USE
                if a.is_some() && index > 0 && items[index - 1].1 == *a
                    || b.is_some() && items.get(index + 2).is_some_and(|item| item.1 == *b) =>
            {
                "spacing.import_groups"
            }
            _ => continue,
        };

        if let Some(gap) = Gap::between(source, left, right, offset) {
            gap.require(source, id, true);
        }
    }
}
