//! Locate whitespace between siblings, outside comments, attributes and opaque token trees.

use std::ops;

use ra_ap_syntax::{SyntaxKind, SyntaxNode};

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
