//! Inspect original manifest tables, including inactive targets, without resolving builds.

use std::{collections, fs, iter, ops, path};

use cargo_metadata::{Metadata, Package};
use toml_edit::{Document, Item, TableLike};

use super::features;
use crate::config::Config;
use crate::report::{Report, Source};
use crate::rules;

const BINARY: &str = "dependencies.binary_dependency_in_library";
const TOOLS: &str = "dependencies.tool_boundary_violation";

struct Member<'input> {
    library: bool,
    members: &'input collections::BTreeSet<&'input str>,
    name: &'input str,
    shared: Option<&'input dyn TableLike>,
}

impl Member<'_> {
    fn edge(&self, source: &mut Source<'_>, alias: &str, item: &Item, span: ops::Range<usize>) {
        let inherited = boolean(item, "workspace");
        let origin = if inherited {
            self.shared.and_then(|deps| deps.get(alias)).unwrap_or(item)
        } else {
            item
        };
        let name = identity(alias, origin);
        let config = source.config;
        let tools = config.packages(TOOLS);
        let leaves = config.shared_leaves();
        let crosses_boundary = self.members.contains(name)
            && origin.get("path").is_some()
            && !contains(leaves, name)
            && contains(tools, name) != contains(tools, self.name);

        features::direct(source, name, item);

        if config.get(TOOLS).enabled && (contains(leaves, self.name) || crosses_boundary) {
            emit(source, TOOLS, span);

            return;
        }

        if self.library && contains(config.packages(BINARY), name) {
            emit(source, BINARY, span.clone());
        }

        if item.is_str() || item.get("version").is_some() {
            emit(source, "dependencies.member_version", span.clone());
        }

        if inherited && item.get("default-features").is_some()
            || !inherited
                && self.shared.is_some_and(|deps| {
                    deps.iter().any(|(key, value)| identity(key, value) == name)
                })
        {
            emit(source, "dependencies.invalid_workspace_inheritance", span);
        }
    }
}

pub(super) fn analyze(
    current: &path::Path,
    data: &Metadata,
    paths: &[path::PathBuf],
    packages: &[String],
    config: &Config,
) -> Result<Vec<Report>, String> {
    let base = data.workspace_root.as_std_path();
    let workspace = read(base, "Cargo.toml")?;
    let policy = workspace.as_item().get("workspace").ok_or("missing workspace table")?;
    let mut reports = vec![];
    let members = data.workspace_packages();
    let selected = manifest_paths(current, paths, data)?;
    let root = selected.is_empty() || selected.contains(&base.join("Cargo.toml"));
    let evidence = root && config.get(rules::DISABLE_DEFAULT_FEATURES).enabled;
    let mut consumers = features::Consumers::new();

    for name in packages {
        if !members.iter().any(|p| p.name.as_str() == name) {
            return Err(format!("unknown package {name}"));
        }
    }

    let names = members.iter().map(|p| p.name.as_str()).collect();

    for package in members {
        let manifest = package.manifest_path.as_std_path();
        let selected_member = selected.is_empty() || selected.contains(manifest);

        if !selected_member && !evidence
            || !packages.is_empty() && !contains(packages, package.name.as_str())
        {
            continue;
        }

        let file = manifest
            .strip_prefix(base)
            .map_err(|e| e.to_string())?
            .to_str()
            .ok_or("invalid manifest path")?
            .replace('\\', "/");
        let doc = read(base, &file)?;
        let mut source = Source::new(&file, doc.raw(), config);
        let member = Member {
            name: package.name.as_str(),
            library: package.targets.iter().any(|t| {
                t.is_lib()
                    || t.is_proc_macro()
                    || t.is_cdylib()
                    || t.is_dylib()
                    || t.is_rlib()
                    || t.is_staticlib()
            }),
            members: &names,
            shared: policy.get("dependencies").and_then(Item::as_table_like),
        };

        for (table, alias, item) in dependencies(doc.as_item()) {
            if boolean(item, "workspace") && (evidence || !packages.is_empty()) {
                consumers.entry(alias.to_owned()).or_default().insert(package.id.clone());
            }

            if selected_member {
                let span = table.key(alias).and_then(toml_edit::Key::span).unwrap_or_default();

                member.edge(&mut source, alias, item, span);
            }
        }

        if selected_member {
            inspect(&mut source, package, doc.as_item(), policy);
            reports.push(source.finish(false));
        }
    }

    if root && let Some(shared) = policy.get("dependencies").and_then(Item::as_table_like) {
        let mut source = Source::new("Cargo.toml", workspace.raw(), config);

        features::workspace(&mut source, data, shared, &consumers, !packages.is_empty());
        reports.push(source.finish(false));
    }

    Ok(reports)
}

fn boolean(item: &Item, key: &str) -> bool {
    item.get(key).and_then(Item::as_bool) == Some(true)
}

fn contains(names: &[String], value: &str) -> bool {
    names.iter().any(|name| name == value)
}

fn dependencies(root: &Item) -> impl Iterator<Item = (&dyn TableLike, &str, &Item)> {
    let targets = root
        .get("target")
        .and_then(Item::as_table_like)
        .into_iter()
        .flat_map(|targets| targets.iter().map(|(_, target)| target));

    iter::once(root)
        .chain(targets)
        .flat_map(|table| {
            ["dependencies", "dev-dependencies", "build-dependencies"]
                .into_iter()
                .filter_map(|section| table.get(section)?.as_table_like())
        })
        .flat_map(|table| table.iter().map(move |(key, value)| (table, key, value)))
}

fn emit(source: &mut Source<'_>, id: &'static str, span: ops::Range<usize>) {
    source.emit(id, span, rules::message(id).into());
}

pub(super) fn enabled(config: &Config) -> bool {
    ["workspace.", "dependencies."].iter().any(|prefix| config.enabled(prefix))
}

fn identity<'input>(name: &'input str, item: &'input Item) -> &'input str {
    item.get("package").and_then(Item::as_str).unwrap_or(name)
}

fn inspect(source: &mut Source<'_>, package: &Package, root: &Item, workspace: &Item) {
    let name = package.name.as_str();

    if matches!(name, "common" | "core" | "shared" | "utils") {
        emit(source, "workspace.generic_crate_name", package_span(root));
    }

    if let Some(table) = root.get("package") {
        if !table.get("edition").is_some_and(|value| boolean(value, "workspace"))
            || package.edition.as_str() != "2024"
        {
            emit(
                source,
                "workspace.invalid_edition_policy",
                table.get("edition").and_then(Item::span).unwrap_or_else(|| package_span(root)),
            );
        }

        if let Some(value) = table.get("autotests")
            && value.as_bool() == Some(false)
        {
            emit(source, "workspace.disabled_test_autodiscovery", value.span().unwrap_or_default());
        }
    }

    if workspace.get("lints").is_some()
        && !root.get("lints").is_some_and(|lints| boolean(lints, "workspace"))
    {
        emit(source, "workspace.missing_lint_inheritance", package_span(root));
    }

    features::forwarded(source, package, root);
}

fn manifest_paths(
    current: &path::Path,
    paths: &[path::PathBuf],
    data: &Metadata,
) -> Result<collections::BTreeSet<path::PathBuf>, String> {
    let members = data.workspace_packages();
    let mut selected = collections::BTreeSet::new();

    for file in paths {
        let path =
            current.join(file).canonicalize().map_err(|e| format!("{}: {e}", file.display()))?;

        if path != data.workspace_root.as_std_path().join("Cargo.toml")
            && !members.iter().any(|p| p.manifest_path.as_std_path() == path)
        {
            return Err(format!("not a workspace manifest: {}", file.display()));
        }

        selected.insert(path);
    }

    Ok(selected)
}

fn package_span(root: &Item) -> ops::Range<usize> {
    root.get("package")
        .and_then(|package| package.get("name"))
        .and_then(Item::span)
        .unwrap_or_default()
}

pub(super) fn policy(id: &str) -> bool {
    ["workspace.", "dependencies."].iter().any(|prefix| id.starts_with(prefix))
}

fn read(base: &path::Path, file: &str) -> Result<Document<String>, String> {
    let text = fs::read_to_string(base.join(file)).map_err(|e| format!("{file}: {e}"))?;

    Document::parse(text).map_err(|e| format!("{file}: {e}"))
}
