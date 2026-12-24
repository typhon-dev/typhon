//! Lint physical line thresholds and authored module headers independently of formatting.

use crate::report::Source;
use crate::rules::{COHESION, DOCS, EXCESSIVE, RULES};

pub(super) fn lint(source: &mut Source<'_>, rust: &str, offset: usize) {
    let lines = source.text.lines().count();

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

    if !rust.starts_with("//!") {
        source.emit(DOCS, offset..offset, message(DOCS).into());
    }
}

fn message(id: &str) -> &'static str {
    RULES.iter().find(|rule| rule.id == id).unwrap().message
}
