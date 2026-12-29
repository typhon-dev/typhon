//! Lint physical line thresholds and authored module headers independently of formatting.

use std::path;

use ra_ap_syntax::{AstNode, SyntaxNode, ast};

use crate::report::Source;
use crate::rules::{COHESION, DOCS, EXCESSIVE, message};

pub(super) fn fragments(source: &mut Source<'_>, root: &SyntaxNode) {
    let Some(parent) = path::Path::new(source.path).parent() else { return };

    for call in root.descendants().filter_map(ast::MacroCall::cast) {
        if !call.path().is_some_and(|name| name.syntax().text() == "include") {
            continue;
        }

        let Some(tokens) = call.token_tree() else { continue };
        let text = tokens.syntax().text().to_string();
        let Some(file) = text
            .get(1..text.len().saturating_sub(1))
            .and_then(|value| value.trim().strip_prefix('"')?.strip_suffix('"'))
        else {
            continue;
        };

        if !file.contains(['"', '\\'])
            && path::Path::new(file)
                .components()
                .all(|part| matches!(part, path::Component::Normal(_)))
        {
            source.fragment(parent.join(file).to_string_lossy().replace('\\', "/"));
        }
    }
}

pub(super) fn lint(source: &mut Source<'_>, rust: &str, offset: usize) {
    let lines = source.text.lines().count();

    for id in [EXCESSIVE, COHESION] {
        let rule = source.config.get(id);

        if rule.enabled
            && let Some(minimum) = rule.minimum()
            && lines >= minimum
        {
            source.emit(
                id,
                0..0,
                format!("{lines} lines (threshold {}). {}", minimum, message(id)),
            );

            break;
        }
    }

    if source.path.ends_with("/tests/fixtures.rs") && !source.path.contains("/src/") {
        let id = "fixtures.unintended_test_target";

        source.emit(id, offset..offset, message(id).into());
    }

    if !rust.starts_with("//!") {
        source.emit(DOCS, offset..offset, message(DOCS).into());
    }
}
