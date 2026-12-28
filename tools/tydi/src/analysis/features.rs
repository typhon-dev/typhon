//! Check direct Cargo feature requests, never the additive feature set of a resolved build.

use std::cell::OnceCell;
use std::collections;

use cargo_metadata::{Metadata, MetadataCommand, Package, PackageId};
use toml_edit::{Item, TableLike, Value};

use crate::report::Source;
use crate::rules::{self, CONSUMER_FEATURES, DISABLE_DEFAULT_FEATURES, EXPLICIT_FEATURES};

pub(super) type Consumers = collections::BTreeMap<String, collections::BTreeSet<PackageId>>;

fn check(source: &mut Source<'_>, package: &str, feature: &str, value: &Value) {
    let forbidden = source
        .config
        .get(EXPLICIT_FEATURES)
        .settings
        .as_ref()
        .and_then(|settings| settings.forbidden.as_deref())
        .unwrap_or_default();

    if feature == "default"
        || forbidden.iter().any(|pair| pair.split_once('/') == Some((package, feature)))
    {
        source.emit(
            EXPLICIT_FEATURES,
            value.span().unwrap_or_default(),
            format!("Request individual features instead of `{package}/{feature}`."),
        );
    }
}

fn declares_default(
    data: &Metadata,
    graph: &OnceCell<Option<Metadata>>,
    consumers: &Consumers,
    alias: &str,
    item: &Item,
) -> Option<bool> {
    let name = item.get("package").and_then(Item::as_str).unwrap_or(alias);
    let resolved = || {
        graph
            .get_or_init(|| {
                MetadataCommand::new()
                    .current_dir(data.workspace_root.as_std_path())
                    .other_options(vec![
                        "--locked".into(),
                        "--offline".into(),
                        "--all-features".into(),
                    ])
                    .exec()
                    .ok()
            })
            .as_ref()
    };
    let package = if let Some(path) = item.get("path").and_then(Item::as_str) {
        let manifest =
            data.workspace_root.as_std_path().join(path).join("Cargo.toml").canonicalize().ok()?;
        let matches =
            |p: &&Package| p.name.as_str() == name && p.manifest_path.as_std_path() == manifest;

        data.packages.iter().find(matches).or_else(|| resolved()?.packages.iter().find(matches))?
    } else {
        // Only actual inheriting members can identify the locked package for this root key.
        let members = consumers.get(alias)?;

        resolved_package(resolved()?, name, alias, members)?
    };

    Some(package.features.contains_key("default"))
}

pub(super) fn direct(source: &mut Source<'_>, name: &str, item: &Item) {
    if !source.config.get(EXPLICIT_FEATURES).enabled {
        return;
    }

    if let Some(features) = item.get("features").and_then(Item::as_array) {
        for value in features {
            if let Some(feature) = value.as_str() {
                check(source, name, feature, value);
            }
        }
    }
}

pub(super) fn forwarded(source: &mut Source<'_>, package: &Package, root: &Item) {
    let Some(table) = root.get("features").and_then(Item::as_table_like) else { return };

    if !source.config.get(EXPLICIT_FEATURES).enabled {
        return;
    }

    for value in table.iter().filter_map(|(_, features)| features.as_array()).flatten() {
        let Some((key, feature)) = value.as_str().and_then(|s| s.split_once('/')) else { continue };
        let alias = key.strip_suffix('?').unwrap_or(key);
        let mut names = package
            .dependencies
            .iter()
            .filter(|dep| dep.rename.as_deref().unwrap_or(&dep.name) == alias)
            .map(|dep| dep.name.as_str());
        let Some(name) = names.next() else { continue };

        if names.all(|other| other == name) {
            check(source, name, feature, value);
        } else {
            source.limitation(&format!("{EXPLICIT_FEATURES}: ambiguous package for `{alias}`"));
        }
    }
}

fn resolved_package<'graph>(
    graph: &'graph Metadata,
    name: &str,
    alias: &str,
    members: &collections::BTreeSet<PackageId>,
) -> Option<&'graph Package> {
    let key = alias.replace('-', "_");
    let edges = graph
        .resolve
        .as_ref()?
        .nodes
        .iter()
        .filter(|node| members.contains(&node.id))
        .flat_map(|node| &node.deps)
        .filter(|dep| dep.name == key)
        .map(|dep| &dep.pkg);
    let mut matches = graph.packages.iter().filter(|package| {
        package.name.as_str() == name && edges.clone().any(|id| id == &package.id)
    });
    let package = matches.next()?;

    matches.next().is_none().then_some(package)
}

pub(super) fn workspace(
    source: &mut Source<'_>,
    data: &Metadata,
    shared: &dyn TableLike,
    consumers: &Consumers,
    scoped: bool,
) {
    let graph = OnceCell::new();

    for (alias, item) in shared.iter() {
        if scoped && !consumers.contains_key(alias) {
            continue;
        }

        if let Some(table) = item.as_table_like()
            && table.get("features").and_then(Item::as_array).is_some_and(|list| !list.is_empty())
            && let Some(span) = table.key("features").and_then(toml_edit::Key::span)
        {
            source.emit(CONSUMER_FEATURES, span, rules::message(CONSUMER_FEATURES).into());
        }

        let control = item.get("default-features");

        if !source.config.get(DISABLE_DEFAULT_FEATURES).enabled
            || control.and_then(Item::as_bool) == Some(false)
        {
            continue;
        }

        match declares_default(data, &graph, consumers, alias, item) {
            Some(true) => {
                let span = control.and_then(Item::span).or_else(|| shared.key(alias)?.span());
                let id = DISABLE_DEFAULT_FEATURES;

                source.emit(id, span.unwrap_or_default(), rules::message(id).into());
            }
            Some(false) => {}
            None => source.limitation(&format!(
                "{DISABLE_DEFAULT_FEATURES}: cannot confirm declared features for `{alias}` from locked offline metadata"
            )),
        }
    }
}
