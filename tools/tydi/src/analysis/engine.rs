//! Select and check immutable Rust inputs without building any analyzed package.

use std::{fs, path};

use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, SyntaxNode, WalkEvent, ast};
use rayon::prelude::*;
use serde_json as _;

use super::modules::{self, Facts};
use super::{declarations, fixtures, imports, manifests, source, spacing, thought_groups};
use crate::config::Config;
use crate::report::{Report, Source};
use crate::rules::{Domain, PARSE};
use crate::workspace;

/// Select inputs and reporting policy for one read-only pass.
#[derive(Debug, Clone, Copy, Default)]
pub struct Request<'input> {
    /// Fail for advisories without changing their severity.
    pub deny_warnings: bool,
    /// Select formatting instead of linting. Both modes report syntax errors.
    pub domain: Domain,
    /// Enabled rule IDs, or an empty slice for all applicable rules.
    pub ids: &'input [String],
    /// Cargo package names. Mutually exclusive with paths.
    pub packages: &'input [String],
    /// Paths relative to the working directory.
    pub paths: &'input [path::PathBuf],
    /// Generate manual formatting previews, not machine-applicable edits.
    pub preview: bool,
}

/// Resolve a workspace and check a set of paths or Cargo packages.
///
/// # Errors
/// Returns a selection, configuration or workspace error before scanning.
pub fn analyze(current: &path::Path, request: Request<'_>) -> Result<Report, String> {
    let Request { paths, packages, ids, domain, deny_warnings, preview } = request;

    if !paths.is_empty() && !packages.is_empty() {
        return Err("choose paths or packages, not both".into());
    }

    let base = workspace::find_root(current)?;
    let mut config = Config::load(&base)?;

    config.select(ids, domain)?;

    let explicit = paths.iter().any(|path| path.ends_with("Cargo.toml"));
    let only_manifests = !ids.is_empty() && ids.iter().all(|id| manifests::policy(id));
    let data = (explicit || paths.is_empty()).then(|| workspace::metadata(&base)).transpose()?;
    let mut cargo = vec![];

    if let Some(metadata) = &data {
        config.validate_members(metadata)?;

        if explicit {
            if !manifests::enabled(&config) || ids.iter().any(|id| !manifests::policy(id)) {
                return Err("select manifest rules for Cargo.toml".into());
            }

            let selected = manifests::members(current, paths, metadata)?;

            cargo = manifests::analyze(&base, metadata, &selected, &config)?;
        } else if manifests::enabled(&config) {
            cargo = manifests::analyze(&base, metadata, packages, &config)?;
        }
    } else if ids.iter().any(|id| manifests::policy(id)) {
        return Err("select a package or workspace for manifest rules".into());
    }

    if explicit || only_manifests {
        return Ok(Report::merge(cargo, deny_warnings));
    }

    let files = workspace::discover(data.as_ref(), &base, current, paths, packages)?;

    let (mut reports, facts): (Vec<_>, Vec<_>) = files
        .par_iter()
        .map(|file| {
            let text = match fs::read_to_string(base.join(file)) {
                Ok(text) => text,
                Err(error) => {
                    let mut report = Report::failure(format!("{file}: {error}"));

                    report.work.reads += 1;

                    return (report, None);
                }
            };

            let mut source = Source::new(file, &text, &config);

            source.report.work.reads += 1;
            source.report.work.bytes += text.len();

            let facts = inspect(&mut source, domain);
            let report = source.finish(preview);

            (report, facts.map(|facts| (file.clone(), text, facts)))
        })
        .unzip();

    let indexed = config.enabled("modules.facade_exports")
        || config.enabled("modules.nesting")
        || fixtures::calls(&config);

    if indexed {
        reports.extend(modules::resolve(
            &base,
            &config,
            &files,
            facts.into_iter().flatten().collect(),
        ));
    }

    reports.extend(cargo);

    let mut report = Report::merge(reports, deny_warnings);

    report.work.files = files.len();
    report.work.indexes = usize::from(indexed);

    Ok(report)
}

fn inspect(source: &mut Source<'_>, domain: Domain) -> Option<Facts> {
    let text = source.text;
    let rust = text.strip_prefix('\u{feff}').unwrap_or(text);
    let offset = text.len() - rust.len();

    source.report.work.parses += 1;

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
                let root = parsed.syntax_node();

                if source.config.enabled("source.module_docs") && rust.contains("include") {
                    source::fragments(source, &root);
                }

                if [
                    "conventions.",
                    "declarations.",
                    "method_ordering.",
                    "implementations.",
                    "modules.named_modules",
                    "modules.test_module_name",
                ]
                .iter()
                .any(|id| source.config.enabled(id))
                {
                    declarations::lint(source, &root);
                }

                if source.config.enabled("imports.") {
                    imports::lint(source, &root);
                }

                if source.config.enabled("tests.")
                    || source.config.enabled("fixtures.")
                    || source.config.enabled("attributes.")
                {
                    fixtures::lint(source, &root);
                }

                if source.config.enabled("modules.") || fixtures::calls(source.config) {
                    return Some(modules::inspect(source, &root));
                }
            }
        }
        Domain::Format if errors.is_empty() => structure(source, &parsed.syntax_node(), offset),
        Domain::Format => {
            source.limitation("skipped formatting because the file contains syntax errors");
        }
    }

    None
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
    let shadowed = thought_groups::shadowed_names(root);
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
            SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST => {
                spacing::declarations(source, &node, offset);
                spacing::groups(source, &node, offset);
            }
            SyntaxKind::ASSOC_ITEM_LIST | SyntaxKind::EXTERN_ITEM_LIST => {
                spacing::declarations(source, &node, offset);
            }
            SyntaxKind::STMT_LIST => {
                spacing::declarations(source, &node, offset);
                thought_groups::check(source, &node, offset, &shadowed);
            }
            _ => {}
        }
    }
}
