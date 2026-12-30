//! Select and check immutable Rust inputs without building any analyzed package.

use std::io::Read as _;
use std::{fs, io, path};

use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, SyntaxNode, WalkEvent, ast};
use rayon::prelude::*;

use super::modules::{self, Facts};
use super::{
    contracts,
    declarations,
    edits,
    fixtures,
    imports,
    manifests,
    source,
    spacing,
    thought_groups,
    writer,
};
use crate::config::Config;
use crate::report::{Report, Source};
use crate::rules::{Domain, IMPORT_GROUPS, PARSE};
use crate::workspace;

/// Select inputs and reporting policy for one analysis.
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
    /// Include formatting differences, including manual-only suggestions.
    pub preview: bool,
}

/// Resolve a workspace and check a set of paths or Cargo packages.
///
/// # Errors
/// Returns a selection, configuration or workspace error before scanning.
pub fn analyze(current: &path::Path, request: Request<'_>) -> Result<Report, String> {
    run(current, request, false)
}

/// Apply only validated whitespace edits and report any unresolved formatting issues.
///
/// # Errors
/// Rejects lint requests, unsupported inputs and invalid configuration before writing.
/// Per-file failures are recorded in the report, including any paths already replaced.
pub fn format(current: &path::Path, request: Request<'_>) -> Result<Report, String> {
    if request.domain != Domain::Format {
        return Err("only formatting requests can write files".into());
    }

    for path in request.paths {
        writer::check_path(&current.join(path)).map_err(|e| format!("{}: {e}", path.display()))?;
    }

    run(current, request, true)
}

fn inspect(
    source: &mut Source<'_>,
    domain: Domain,
    preview: bool,
) -> (Option<Facts>, Option<edits::Candidate>) {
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

                if source.config.enabled("source.missing_module_docs") && rust.contains("include") {
                    source::fragments(source, &root);
                }

                if [
                    "conventions.",
                    "declarations.",
                    "method_ordering.",
                    "implementations.",
                    "modules.legacy_mod_file",
                    "modules.nested_test_module",
                    "modules.invalid_test_module_name",
                    "modules.ungated_test_module",
                ]
                .iter()
                .any(|id| source.config.enabled(id))
                {
                    declarations::lint(source, &root);
                }

                if source.config.enabled("imports.") || source.config.get(IMPORT_GROUPS).enabled {
                    imports::lint(source, &root);
                }

                let mut contracts = contracts::File::default();

                if source.config.enabled("tests.") || source.config.enabled("fixtures.") {
                    fixtures::lint(source, &root, &mut contracts);
                }

                if source.config.enabled("modules.")
                    || fixtures::calls(source.config)
                    || source.config.get(contracts::HELPER).enabled
                    || source.config.get(contracts::DUPLICATE).enabled
                {
                    let mut facts = modules::inspect(source, &root);

                    facts.contracts = contracts;

                    return (Some(facts), None);
                }
            }
        }
        Domain::Format if errors.is_empty() => {
            let root = parsed.syntax_node();

            structure(source, &root, offset);

            return (None, edits::plan(source, &root, offset, preview));
        }
        Domain::Format => {
            source.limitation("skipped formatting because the file contains syntax errors");
        }
    }

    (None, None)
}

fn read(path: &path::Path, write: bool) -> io::Result<(String, Option<fs::Metadata>)> {
    if !write {
        return Ok((fs::read_to_string(path)?, None));
    }

    writer::check_path(path)?;

    let mut file = fs::File::open(path)?;
    let metadata = file.metadata()?;
    let mut text = String::new();

    file.read_to_string(&mut text)?;

    Ok((text, Some(metadata)))
}

fn run(current: &path::Path, request: Request<'_>, write: bool) -> Result<Report, String> {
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

        if explicit && (!manifests::enabled(&config) || ids.iter().any(|id| !manifests::policy(id)))
        {
            return Err("select manifest rules for Cargo.toml".into());
        }

        if manifests::enabled(&config) {
            cargo = manifests::analyze(current, metadata, paths, packages, &config)?;
        }
    } else if ids.iter().any(|id| manifests::policy(id)) {
        return Err("select a package or workspace for manifest rules".into());
    }

    if explicit || only_manifests {
        return Ok(Report::merge(cargo, deny_warnings));
    }

    let files = workspace::discover(data.as_ref(), &base, current, paths, packages)?;
    let results: Vec<_> = files
        .par_iter()
        .map(|file| {
            let (text, metadata) = match read(&base.join(file), write) {
                Ok(text) => text,
                Err(error) => {
                    let mut report = Report::failure(format!("{file}: {error}"));

                    report.work.reads += 1;

                    return (report, None, None);
                }
            };
            let mut source = Source::new(file, &text, &config);

            source.report.work.reads += 1;
            source.report.work.bytes += text.len();

            let (facts, candidate) = inspect(&mut source, domain, preview);
            let report = source.finish(preview);

            if let Some((candidate, metadata)) = candidate.zip(metadata) {
                let change = writer::Change { candidate, metadata, original: text };

                return (report, None, Some(change));
            }

            (report, facts.map(|facts| (file.clone(), text, facts)), None)
        })
        .collect();
    let (mut reports, facts, changes): (Vec<_>, Vec<_>, Vec<_>) = results.into_iter().collect();

    if write {
        writer::apply(&base, &files, changes, &mut reports);
    }

    let indexed = config.enabled("modules.namespace_export_in_facade")
        || config.enabled("modules.nested_facade")
        || fixtures::calls(&config)
        || config.get(contracts::DUPLICATE).enabled
        || config.get(contracts::HELPER).enabled;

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

pub(super) fn structure(source: &mut Source<'_>, root: &SyntaxNode, offset: usize) {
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
