//! Inspect original manifest tables, including inactive targets, without resolving builds.

use std::{collections, fs, ops, path};

use cargo_metadata::{Metadata, Package};
use toml_edit::{Document, Item, TableLike};

use crate::config::Config;
use crate::report::{Report, Source};
use crate::rules;

const BINARY: &str = "dependencies.binary_only";
const DIRECTION: &str = "dependencies.direction";
const FORWARD: &str = "features.forwarding";
const GATE: &str = "features.optional_dependency_gate";
const TOOLS: &str = "dependencies.tool_dependency";

struct Member<'input> {
    aliases: collections::BTreeMap<String, Vec<String>>,
    library: bool,
    name: &'input str,
    root: &'input Item,
    shared: Option<&'input dyn TableLike>,
}

impl Member<'_> {
    fn dependencies(&mut self, source: &mut Source<'_>, table: &Item) {
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(deps) = table.get(section).and_then(Item::as_table_like) else { continue };

            for (key, item) in deps.iter() {
                let range = deps.key(key).and_then(toml_edit::Key::span).unwrap_or_default();

                self.edge(source, key, item, range, section == "dependencies");
            }
        }
    }

    fn edge(
        &mut self,
        source: &mut Source<'_>,
        alias: &str,
        item: &Item,
        span: ops::Range<usize>,
        normal: bool,
    ) {
        let inherited = boolean(item, "workspace");

        let origin = if inherited {
            self.shared.and_then(|deps| deps.get(alias)).unwrap_or(item)
        } else {
            item
        };

        let name = identity(alias, origin);
        let config = source.config;
        let tools = config.packages(TOOLS);

        if normal {
            self.aliases.entry(name.to_owned()).or_default().push(alias.to_owned());
        }

        if config.get(TOOLS).enabled && contains(tools, name) && !contains(tools, self.name) {
            emit(source, TOOLS, span);

            return;
        }

        if self.library && contains(config.packages(BINARY), name) {
            emit(source, BINARY, span.clone());
        }

        if config
            .get(DIRECTION)
            .settings
            .as_ref()
            .and_then(|s| s.forbidden.as_ref())
            .is_some_and(|pairs| pairs.iter().any(|[from, to]| from == self.name && to == name))
        {
            emit(source, DIRECTION, span.clone());
        }

        if item.is_str() || item.get("version").is_some() {
            emit(source, "dependencies.centralized_versions", span.clone());
        }

        if inherited && item.get("default-features").is_some()
            || !inherited
                && self.shared.is_some_and(|deps| {
                    deps.iter().any(|(key, value)| identity(key, value) == name)
                })
        {
            emit(source, "dependencies.inherit_workspace", span.clone());
        }

        if contains(config.packages(GATE), name)
            && (!boolean(item, "optional") || !feature(self.root, alias, &format!("dep:{alias}")))
        {
            emit(source, GATE, span);
        }
    }

    fn forwarding(&self, source: &mut Source<'_>) {
        let Some(chains) =
            source.config.get(FORWARD).settings.as_ref().and_then(|s| s.chains.as_ref())
        else {
            return;
        };

        let mut seen = collections::BTreeSet::new();

        for pair in chains.iter().flat_map(|chain| chain.windows(2)) {
            let Some((from, key)) = pair[0].split_once('/') else { continue };
            let Some((to, target)) = pair[1].split_once('/') else { continue };

            if from != self.name || !seen.insert(pair) {
                continue;
            }

            let forwards = self.aliases.get(to).is_some_and(|names| {
                names.iter().any(|alias| feature(self.root, key, &format!("{alias}/{target}")))
            });

            if !forwards {
                let span = self
                    .root
                    .get("features")
                    .and_then(Item::as_table_like)
                    .and_then(|table| table.key(key))
                    .and_then(toml_edit::Key::span)
                    .unwrap_or_else(|| package_span(self.root));

                source.emit(
                    FORWARD,
                    span,
                    format!("{} Expected {} -> {}.", rules::message(FORWARD), pair[0], pair[1]),
                );
            }
        }
    }
}

pub(super) fn analyze(
    base: &path::Path,
    data: &Metadata,
    packages: &[String],
    config: &Config,
) -> Result<Vec<Report>, String> {
    let workspace = read(base, "Cargo.toml")?;
    let policy = workspace.as_item().get("workspace").ok_or("missing workspace table")?;
    let mut reports = vec![];
    let members = data.workspace_packages();

    for name in packages {
        if !members.iter().any(|p| p.name.as_str() == name) {
            return Err(format!("unknown package {name}"));
        }
    }

    for package in members {
        if !packages.is_empty() && !contains(packages, package.name.as_str()) {
            continue;
        }

        let file = package
            .manifest_path
            .as_std_path()
            .strip_prefix(base)
            .map_err(|e| e.to_string())?
            .to_str()
            .ok_or("invalid manifest path")?
            .replace('\\', "/");

        let doc = read(base, &file)?;
        let mut source = Source::new(&file, doc.raw(), config);

        inspect(&mut source, package, doc.as_item(), policy);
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

fn emit(source: &mut Source<'_>, id: &'static str, span: ops::Range<usize>) {
    source.emit(id, span, rules::message(id).into());
}

pub(super) fn enabled(config: &Config) -> bool {
    ["workspace.", "dependencies.", "features."].iter().any(|prefix| config.enabled(prefix))
}

fn feature(root: &Item, key: &str, expected: &str) -> bool {
    root.get("features")
        .and_then(|features| features.get(key))
        .and_then(Item::as_array)
        .is_some_and(|items| items.iter().any(|item| item.as_str() == Some(expected)))
}

fn identity<'input>(name: &'input str, item: &'input Item) -> &'input str {
    item.get("package").and_then(Item::as_str).unwrap_or(name)
}

fn inspect(source: &mut Source<'_>, package: &Package, root: &Item, workspace: &Item) {
    let name = package.name.as_str();

    let library = package.targets.iter().any(|t| {
        t.is_lib()
            || t.is_proc_macro()
            || t.is_cdylib()
            || t.is_dylib()
            || t.is_rlib()
            || t.is_staticlib()
    });

    let mut member = Member {
        name,
        library,
        root,
        shared: workspace.get("dependencies").and_then(Item::as_table_like),
        aliases: collections::BTreeMap::new(),
    };

    if matches!(name, "common" | "core" | "shared" | "utils") {
        emit(source, "workspace.crate_name", package_span(root));
    }

    if workspace.get("lints").is_some()
        && !root.get("lints").is_some_and(|lints| boolean(lints, "workspace"))
    {
        emit(source, "workspace.workspace_lints", package_span(root));
    }

    member.dependencies(source, root);

    if let Some(targets) = root.get("target").and_then(Item::as_table_like) {
        for (_, target) in targets.iter() {
            member.dependencies(source, target);
        }
    }

    member.forwarding(source);
}

pub(super) fn members(
    current: &path::Path,
    paths: &[path::PathBuf],
    data: &Metadata,
) -> Result<Vec<String>, String> {
    let members = data.workspace_packages();
    let mut names = vec![];

    for file in paths {
        let path =
            current.join(file).canonicalize().map_err(|e| format!("{}: {e}", file.display()))?;

        let member = members
            .iter()
            .find(|p| p.manifest_path.as_std_path() == path)
            .ok_or_else(|| format!("not a member manifest: {}", file.display()))?;

        names.push(member.name.to_string());
    }

    Ok(names)
}

fn package_span(root: &Item) -> ops::Range<usize> {
    root.get("package")
        .and_then(|package| package.get("name"))
        .and_then(Item::span)
        .unwrap_or_default()
}

pub(super) fn policy(id: &str) -> bool {
    ["workspace.", "dependencies.", "features."].iter().any(|prefix| id.starts_with(prefix))
}

fn read(base: &path::Path, file: &str) -> Result<Document<String>, String> {
    let text = fs::read_to_string(base.join(file)).map_err(|e| format!("{file}: {e}"))?;

    Document::parse(text).map_err(|e| format!("{file}: {e}"))
}
