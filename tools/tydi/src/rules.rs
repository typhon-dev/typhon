//! Shared identifiers and default expectations for the compiled rule catalog.

mod declarations;
mod implementations;
mod source;
mod spacing;
mod thought_groups;

use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, SyntaxNode, WalkEvent, ast};

use crate::report::Source;

pub(crate) const COHESION: &str = "file_lines.cohesion";
pub(crate) const DOCS: &str = "source.module_docs";
pub(crate) const EXCESSIVE: &str = "file_lines.excessive";
pub(crate) const PARSE: &str = "source.parse";

pub(crate) const RULES: &[Rule] = &[
    Rule {
        id: PARSE,
        example: "Close the parameter list in `fn run( {}` before checking layout.",
        rationale: "A broken syntax tree cannot establish reliable formatting boundaries.",
        scope: "Rust 2024 syntax only, not type checking. This error cannot be disabled.",
        owner: None,
        minimum: None,
        message: "Correct invalid Rust before checking structure.",
    },
    Rule {
        id: DOCS,
        example: "Start a parser module with `//! Parse tokens into expressions.`",
        rationale: "A module header tells readers what the file owns.",
        scope: "Checks the initial marker after an optional UTF-8 BOM, not prose quality.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Begin the file with //! documentation describing its responsibility.",
    },
    Rule {
        id: COHESION,
        example: "At the defaults, 501 lines prompt a review; 500 do not.",
        rationale: "Long files can hide unrelated responsibilities. Review cohesion before splitting.",
        scope: "Physical lines, including comments and blanks. Only the highest enabled threshold fires.",
        owner: Some(Domain::Lint),
        minimum: Some(501),
        message: "Review whether this file has distinct responsibilities.",
    },
    Rule {
        id: EXCESSIVE,
        example: "At the defaults, 1,000 lines produce one error, not an additional warning.",
        rationale: "Oversized files make independent responsibilities difficult to navigate.",
        scope: "Physical lines, including comments and blanks. A final newline adds no extra line.",
        owner: Some(Domain::Lint),
        minimum: Some(1000),
        message: "Extract distinct responsibilities from this oversized file.",
    },
    Rule {
        id: "spacing.declaration_spacing",
        example: "struct Item;\n\nimpl Item {}",
        rationale: "Separate sibling declarations without detaching their documentation.",
        scope: "Includes bodyless functions, not fields, variants or constant runs.",
        owner: Some(Domain::Format),
        minimum: None,
        message: "Leave one blank line between sibling declarations.",
    },
    thought_group(
        "thought_groups.blank_after_assert_group",
        "Leave one blank line after a test assertion group.",
        "assert!(ready);\n\nfinish();",
    ),
    thought_group(
        "thought_groups.blank_after_binding_group",
        "Leave one blank line after a binding group.",
        "let id = read();\n\nsave(id);",
    ),
    thought_group(
        "thought_groups.blank_after_block",
        "Leave one blank line after a block statement.",
        "if ready { run(); }\n\nfinish();",
    ),
    thought_group(
        "thought_groups.blank_after_multiline_let",
        "Leave one blank line after a multiline binding.",
        "let id = input\n    .read();\n\nsave(id);",
    ),
    thought_group(
        "thought_groups.blank_before_assert_group",
        "Leave one blank line before a test assertion group.",
        "prepare();\n\nassert!(ready);",
    ),
    thought_group(
        "thought_groups.blank_before_binding_group",
        "Leave one blank line before a binding group.",
        "prepare();\n\nlet id = read();",
    ),
    thought_group(
        "thought_groups.blank_before_block",
        "Leave one blank line before a block statement.",
        "prepare();\n\nif ready { run(); }",
    ),
    thought_group(
        "thought_groups.blank_before_break",
        "Leave one blank line before `break`.",
        "save();\n\nbreak;",
    ),
    thought_group(
        "thought_groups.blank_before_continue",
        "Leave one blank line before `continue`.",
        "skip();\n\ncontinue;",
    ),
    thought_group(
        "thought_groups.blank_before_multiline_let",
        "Leave one blank line before a multiline binding.",
        "prepare();\n\nlet id = input\n    .read();",
    ),
    thought_group(
        "thought_groups.blank_before_return",
        "Leave one blank line before `return`.",
        "save();\n\nreturn;",
    ),
    thought_group(
        "thought_groups.blank_before_tail_expr",
        "Leave one blank line before the final value expression.",
        "save();\n\nOk(())",
    ),
    thought_group(
        "thought_groups.group_consecutive_asserts",
        "Keep consecutive test assertions together.",
        "assert!(ready);\nassert_eq!(count, 1);",
    ),
    thought_group(
        "thought_groups.group_consecutive_bindings",
        "Keep consecutive single-line bindings together.",
        "let x = 1;\nlet y = 2;",
    ),
    lint(
        "modules.named_modules",
        "Use a named module file instead of mod.rs.",
        "Use parser.rs with leaves under parser/.",
    ),
    lint(
        "modules.test_module_name",
        "Name extracted unit-test modules tests.",
        "#[cfg(test)] mod tests;",
    ),
    lint(
        "declarations.grouping",
        "Keep declaration kinds and callable roles in order.",
        "Put constants before traits and ordinary functions before tests.",
    ),
    lint(
        "declarations.group_ordering",
        "Order names within comparable groups and constants before associated types and methods.",
        "fn a() {} followed by fn b() {}",
    ),
    lint(
        "implementations.adjacency",
        "Keep implementations next to their owning declaration.",
        "struct Item; followed by impl Item {}",
    ),
    lint(
        "implementations.ordering",
        "Put inherent implementations first, then sort trait implementations by name.",
        "impl Item {} before impl Display for Item {}",
    ),
    lint(
        "implementations.uniqueness",
        "Keep equivalent implementations together in one block.",
        "Combine two inherent impl Item blocks.",
    ),
    lint(
        "method_ordering.kind_order",
        "Order by role, then constructors, receiver methods and associated functions.",
        "Place from_parts() -> Self before run(&self).",
    ),
    lint("method_ordering.constructors", "Order constructors by name.", "from_parts before new"),
    lint(
        "method_ordering.instance_methods",
        "Order receiver methods by name.",
        "read(&self) before write(&self)",
    ),
    lint(
        "method_ordering.associated_functions",
        "Order other associated functions by name.",
        "check() before validate()",
    ),
    lint(
        "conventions.lifetime_name",
        "Give declared lifetimes descriptive names.",
        "Use 'input instead of 'a.",
    ),
    lint(
        "conventions.vector_construction",
        "Prefer vec![] for an empty standard vector.",
        "let values: Vec<u8> = vec![];",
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
    pub(crate) example: &'static str,
    pub(crate) id: &'static str,
    pub(crate) message: &'static str,
    pub(crate) minimum: Option<usize>,
    pub(crate) owner: Option<Domain>,
    pub(crate) rationale: &'static str,
    pub(crate) scope: &'static str,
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
        Domain::Lint => {
            source::lint(source, rust, offset);

            if errors.is_empty() {
                declarations::lint(source, &parsed.syntax_node());
            }
        }
        Domain::Format if errors.is_empty() => structure(source, &parsed.syntax_node(), offset),
        Domain::Format => {
            source.limitation("skipped formatting because the file contains syntax errors");
        }
    }
}

const fn lint(id: &'static str, message: &'static str, example: &'static str) -> Rule {
    Rule {
        id,
        message,
        example,
        minimum: None,
        owner: Some(Domain::Lint),
        rationale: "Keep related definitions easy to locate and their intent explicit.",
        scope: "Authored declarations with sufficient syntax evidence. No automatic rewrites.",
    }
}

pub(super) fn message(id: &str) -> &'static str {
    RULES.iter().find(|rule| rule.id == id).expect("registered rule").message
}

fn skipped(source: &mut Source<'_>, node: &SyntaxNode, offset: usize) -> bool {
    for attr in node.children().filter_map(ast::Attr::cast) {
        let skip = attr
            .syntax()
            .descendants()
            .filter_map(ast::Meta::cast)
            .filter_map(|meta| meta.as_simple_path())
            .any(|path| path.segments().map(|part| part.syntax().text()).eq(["rustfmt", "skip"]));

        if !skip {
            continue;
        }

        // Honor a possible skip without choosing a host configuration.
        if matches!(attr.meta(), Some(ast::Meta::CfgAttrMeta(_))) {
            let at = offset + usize::from(attr.syntax().text_range().start());

            source.limitation(&format!(
                "conditional rustfmt::skip at byte {at}; skipped formatting this region"
            ));
        }

        return true;
    }

    false
}

fn structure(source: &mut Source<'_>, root: &SyntaxNode, offset: usize) {
    let mut walk = root.preorder();

    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };

        if node.kind() == SyntaxKind::TOKEN_TREE || skipped(source, &node, offset) {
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

const fn thought_group(id: &'static str, message: &'static str, example: &'static str) -> Rule {
    Rule {
        id,
        example,
        message,
        minimum: None,
        owner: Some(Domain::Format),
        rationale: "Keep related statements together and separate them from the next operation.",
        scope: "Between statements, never at block edges. Comments interrupt runs. Assertion groups require a #[test] function.",
    }
}
