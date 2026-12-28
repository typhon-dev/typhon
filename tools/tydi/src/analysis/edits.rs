//! Certify whitespace-only changes independently of the human diff renderer.

use std::collections;

use ra_ap_syntax::{Edition, NodeOrToken, SourceFile, SyntaxKind, SyntaxNode, WalkEvent};

use super::engine;
use crate::report::{Edit, Gap, Report, Source};

pub(super) struct Candidate {
    pub(super) report: Report,
    pub(super) text: String,
}

// The only editable ranges already contain a newline and retain at least one. Punctuation
// adjacency therefore cannot change. Do not infer indentation for inline code or normalize EOLs.
fn editable(whitespace: &str) -> bool {
    let Some((_, indent)) = whitespace.rsplit_once('\n') else { return false };
    let crlf = whitespace.contains("\r\n");

    whitespace.split_inclusive('\n').all(|line| {
        let Some(content) = line.strip_suffix('\n') else { return line == indent };

        content.ends_with('\r') == crlf
            && content
                .strip_suffix('\r')
                .unwrap_or(content)
                .bytes()
                .all(|ch| matches!(ch, b' ' | b'\t'))
    }) && indent.bytes().all(|ch| matches!(ch, b' ' | b'\t'))
}

fn equivalent(before: &SyntaxNode, after: &SyntaxNode) -> bool {
    let events = |root: &SyntaxNode| {
        root.preorder_with_tokens().filter_map(|event| match event {
            WalkEvent::Enter(NodeOrToken::Node(node)) => Some((node.kind(), true, None)),
            WalkEvent::Leave(NodeOrToken::Node(node)) => Some((node.kind(), false, None)),
            WalkEvent::Enter(NodeOrToken::Token(token))
                if token.kind() != SyntaxKind::WHITESPACE =>
            {
                Some((token.kind(), true, Some(token)))
            }
            _ => None,
        })
    };
    let mut right = events(after);

    for (kind, enter, token) in events(before) {
        let Some((other, entering, value)) = right.next() else { return false };

        if kind != other
            || enter != entering
            || token.as_ref().map(ra_ap_syntax::SyntaxToken::text)
                != value.as_ref().map(ra_ap_syntax::SyntaxToken::text)
        {
            return false;
        }
    }

    right.next().is_none()
}

// Inspect token trees too: nested macro invocations can observe their invocation's span.
fn observes_source(root: &SyntaxNode) -> bool {
    let tokens = root.descendants_with_tokens().filter_map(NodeOrToken::into_token);
    let mut tokens = tokens.filter(|t| !t.kind().is_trivia()).peekable();

    while let Some(token) = tokens.next() {
        let name = token.text().trim_start_matches("r#");
        let next = tokens.peek().map(ra_ap_syntax::SyntaxToken::text);
        let renamed =
            next == Some("as") && token.parent_ancestors().any(|n| n.kind() == SyntaxKind::USE);

        if matches!(
            (name, next),
            ("line" | "column" | "include_str" | "include_bytes" | "include", Some("!"))
                | ("caller", Some("("))
                | ("track_caller", _)
        ) || renamed
            && matches!(name, "line" | "column" | "include_str" | "include_bytes" | "include")
        {
            return true;
        }
    }

    false
}

pub(super) fn plan(
    source: &mut Source<'_>,
    root: &SyntaxNode,
    offset: usize,
    preview: bool,
) -> Option<Candidate> {
    if source.conflict {
        source.limitation("conflicting whitespace proposals; no changes made");

        return None;
    }

    if source.gaps.is_empty() {
        return None;
    }

    if observes_source(root) {
        source.limitation("source-sensitive syntax; review spacing manually");

        return None;
    }

    let mut edits = vec![];
    let mut remaining = collections::BTreeMap::new();
    let mut text = String::with_capacity(source.text.len());
    let mut cursor = 0;

    for (&start, gap) in &source.gaps {
        let end = gap.end;
        let space = &source.text[start..end];

        text.push_str(&source.text[cursor..start]);

        if gap.allowed && editable(space) {
            let newline = if space.contains("\r\n") { "\r\n" } else { "\n" };
            let indent = space.rsplit('\n').next().unwrap_or_default();
            let replacement = format!("{}{indent}", newline.repeat(1 + usize::from(gap.separate)));

            text.push_str(&replacement);
            edits.push(Edit { start, end, replacement, path: source.path.to_owned() });
        } else {
            remaining.insert(text.len(), Gap { end: text.len() + space.len(), ..*gap });
            text.push_str(space);
        }

        cursor = end;
    }

    if edits.is_empty() {
        return None;
    }

    text.push_str(&source.text[cursor..]);

    let parsed = SourceFile::parse(&text[offset..], Edition::Edition2024);
    let updated = parsed.syntax_node();

    if !parsed.errors().is_empty() || !equivalent(root, &updated) {
        source.limitation("candidate changed syntax; no changes made");

        return None;
    }

    let mut check = Source::new(source.path, &text, source.config);

    engine::structure(&mut check, &updated, offset);

    // The only remaining gaps must be exactly the original manual ones at their new offsets.
    if check.conflict || check.gaps != remaining {
        source.limitation("candidate did not reach stable spacing; no changes made");

        return None;
    }

    source.report.validated(edits);

    Some(Candidate { report: check.finish(preview), text })
}

#[cfg(test)]
mod tests {
    use std::ops;

    use ra_ap_syntax::{Edition, SourceFile};

    use super::{Source, equivalent};
    use crate::config::Config;

    #[test]
    fn comparison_checks_comment_and_literal_bytes() {
        let tree = |text| SourceFile::parse(text, Edition::Edition2024).syntax_node();
        let before = tree("fn f() { /* a */ g(1); }");

        assert!(equivalent(&before, &tree("fn f() {\n/* a */ g(1); }")));
        assert!(!equivalent(&before, &tree("fn f() { /* b */ g(1); }")));
        assert!(!equivalent(&before, &tree("fn f() { /* a */ g(2); }")));
    }

    #[rstest::rstest]
    #[case::competing(2..2, false)]
    #[case::overlapping(3..5, true)]
    #[case::bad_utf8(1..2, true)]
    #[case::out_of_bounds(6..9, true)]
    fn invalid_plans_fail_closed(#[case] range: ops::Range<usize>, #[case] separate: bool) {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::load(dir.path()).unwrap();
        let mut source = Source::new("a.rs", "π\n\n   ", &config);
        let id = "spacing.declaration_spacing";

        source.propose(2..4, true, id);
        source.propose(range, separate, id);

        assert!(source.conflict);
    }
}
