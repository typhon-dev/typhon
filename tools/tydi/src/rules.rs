//! Shared identifiers and default expectations for the compiled rule catalog.

mod source;
mod spacing;
mod thought_groups;

use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, SyntaxNode, WalkEvent, ast};

use crate::report::Source;

pub(crate) const PARSE: &str = "source.parse";
pub(crate) const DOCS: &str = "source.module_docs";
pub(crate) const COHESION: &str = "file_lines.cohesion";
pub(crate) const EXCESSIVE: &str = "file_lines.excessive";

pub(crate) const RULES: &[Rule] = &[
    Rule {
        id: PARSE,
        owner: None,
        minimum: None,
        message: "Correct invalid Rust before checking structure.",
    },
    Rule {
        id: DOCS,
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Begin the file with //! documentation describing its responsibility.",
    },
    Rule {
        id: COHESION,
        owner: Some(Domain::Lint),
        minimum: Some(501),
        message: "Review whether this file has distinct responsibilities.",
    },
    Rule {
        id: EXCESSIVE,
        owner: Some(Domain::Lint),
        minimum: Some(1000),
        message: "Extract distinct responsibilities from this oversized file.",
    },
    formatting("spacing.declaration_spacing", "Leave one blank line between sibling declarations."),
    formatting(
        "thought_groups.blank_after_assert_group",
        "Leave one blank line after a test assertion group.",
    ),
    formatting(
        "thought_groups.blank_after_binding_group",
        "Leave one blank line after a binding group.",
    ),
    formatting("thought_groups.blank_after_block", "Leave one blank line after a block statement."),
    formatting(
        "thought_groups.blank_after_multiline_let",
        "Leave one blank line after a multiline binding.",
    ),
    formatting(
        "thought_groups.blank_before_assert_group",
        "Leave one blank line before a test assertion group.",
    ),
    formatting(
        "thought_groups.blank_before_binding_group",
        "Leave one blank line before a binding group.",
    ),
    formatting(
        "thought_groups.blank_before_block",
        "Leave one blank line before a block statement.",
    ),
    formatting("thought_groups.blank_before_break", "Leave one blank line before `break`."),
    formatting("thought_groups.blank_before_continue", "Leave one blank line before `continue`."),
    formatting(
        "thought_groups.blank_before_multiline_let",
        "Leave one blank line before a multiline binding.",
    ),
    formatting("thought_groups.blank_before_return", "Leave one blank line before `return`."),
    formatting(
        "thought_groups.blank_before_tail_expr",
        "Leave one blank line before the final value expression.",
    ),
    formatting(
        "thought_groups.group_consecutive_asserts",
        "Keep consecutive test assertions together.",
    ),
    formatting(
        "thought_groups.group_consecutive_bindings",
        "Keep consecutive single-line bindings together.",
    ),
];

/// A request selects exactly one family of rules. Parser integrity is shared.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Domain {
    /// Whitespace and layout only.
    Format,
    /// Non-formatting source policy only.
    #[default]
    Lint,
}

impl Domain {
    pub(crate) const fn command(self) -> &'static str {
        match self {
            Self::Format => "tydi fmt --check",
            Self::Lint => "tydi lint",
        }
    }
}

/// A single configurable constraint. The ID also supplies the configuration namespace.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule {
    pub(crate) id: &'static str,
    pub(crate) message: &'static str,
    pub(crate) minimum: Option<usize>,
    pub(crate) owner: Option<Domain>,
}

pub(crate) fn analyze(source: &mut Source<'_>, domain: Domain) {
    let text = source.text;
    let rust = text.strip_prefix('\u{feff}').unwrap_or(text);
    let offset = text.len() - rust.len();
    let parsed = SourceFile::parse(rust, Edition::Edition2024);
    let errors = parsed.errors();

    for error in &errors {
        let range = error.range();

        source.emit(
            PARSE,
            offset + usize::from(range.start())..offset + usize::from(range.end()),
            error.to_string(),
        );
    }

    match domain {
        // Physical lines and the module header do not require a valid tree.
        Domain::Lint => source::lint(source, rust, offset),
        Domain::Format if errors.is_empty() => structure(source, &parsed.syntax_node(), offset),
        Domain::Format => {
            source.limitation("skipped formatting because the file contains syntax errors");
        }
    }
}

const fn formatting(id: &'static str, message: &'static str) -> Rule {
    Rule { id, message, minimum: None, owner: Some(Domain::Format) }
}

fn structure(source: &mut Source<'_>, root: &SyntaxNode, offset: usize) {
    let mut walk = root.preorder();

    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };

        if node.kind() == SyntaxKind::TOKEN_TREE || skipped(&node) {
            walk.skip_subtree();

            continue;
        }

        match node.kind() {
            SyntaxKind::SOURCE_FILE
            | SyntaxKind::ITEM_LIST
            | SyntaxKind::ASSOC_ITEM_LIST
            | SyntaxKind::EXTERN_ITEM_LIST => spacing::declarations(source, &node, offset),
            SyntaxKind::STMT_LIST => {
                spacing::declarations(source, &node, offset);
                thought_groups::check(source, &node, offset);
            }
            _ => {}
        }
    }
}

fn skipped(node: &SyntaxNode) -> bool {
    node.children()
        .filter_map(ast::Attr::cast)
        .any(|attr| attr.path().is_some_and(|path| path.syntax().text() == "rustfmt::skip"))
}
