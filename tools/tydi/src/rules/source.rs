//! Physical line thresholds, authored module headers and parser integrity.

use ra_ap_syntax::{Edition, SourceFile};

use crate::report::Source;
use crate::rules::{COHESION, DOCS, EXCESSIVE, PARSE, RULES};

pub(super) fn check(source: &mut Source<'_>) {
    let text = source.text;
    let lines = text.lines().count();

    for id in [EXCESSIVE, COHESION] {
        let rule = source.config.get(id);

        if rule.enabled
            && let Some(settings) = rule.settings
            && lines >= settings.minimum
        {
            source.emit(
                id,
                0..0,
                format!("{lines} lines (threshold {}). {}", settings.minimum, message(id)),
            );

            break;
        }
    }

    let rust = text.strip_prefix('\u{feff}').unwrap_or(text);
    let offset = text.len() - rust.len();

    if !rust.starts_with("//!") {
        source.emit(DOCS, offset..offset, message(DOCS).into());
    }

    let parsed = SourceFile::parse(rust, Edition::Edition2024);
    let errors = parsed.errors();

    if errors.is_empty() {
        super::structure(source, &parsed.syntax_node(), offset);
    } else {
        source.limitation("skipped structural checks because the file contains syntax errors");

        for error in errors {
            let range = error.range();

            source.emit(
                PARSE,
                offset + usize::from(range.start())..offset + usize::from(range.end()),
                error.to_string(),
            );
        }
    }
}

fn message(id: &str) -> &'static str {
    RULES.iter().find(|rule| rule.id == id).unwrap().message
}
