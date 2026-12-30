//! Separate local routing checks from cross-file evidence about exported namespaces.

use std::{collections, fs, ops, path};

use ra_ap_syntax::ast::{self, HasAttrs, HasName, HasVisibility};
use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind, SyntaxNode};

use super::declarations::{compact, conditional};
use super::{contracts, fixtures, imports, setup};
use crate::config::Config;
use crate::report::{Report, Source};
use crate::rules;

struct Export {
    alias: String,
    path: String,
    span: ops::Range<usize>,
}

#[derive(Default)]
pub(super) struct Facts {
    children: collections::BTreeMap<String, String>,
    pub(super) contracts: contracts::File,
    exports: Vec<Export>,
    facade: bool,
    namespaces: collections::BTreeSet<String>,
    providers: fixtures::Providers,
    test_edges: Vec<(String, bool)>,
    visible: collections::BTreeSet<String>,
}

fn child(file: &str, module: &ast::Module, name: &str) -> Option<String> {
    let unit = path::Path::new(file);
    let dir = unit.parent()?;

    for attr in module.attrs() {
        if let Some(ast::Meta::KeyValueMeta(meta)) = attr.meta()
            && compact(meta.path()?.syntax()) == "path"
        {
            let value = meta.expr()?.syntax().text().to_string();
            let target = value.strip_prefix('"')?.strip_suffix('"')?;

            if path::Path::new(target)
                .components()
                .any(|part| !matches!(part, path::Component::Normal(_)))
            {
                return None;
            }

            return Some(dir.join(target).to_string_lossy().replace('\\', "/"));
        }
    }

    let base = if entry(file) || file.ends_with("/mod.rs") {
        dir.to_path_buf()
    } else {
        unit.with_extension("")
    };

    Some(base.join(format!("{name}.rs")).to_string_lossy().replace('\\', "/"))
}

fn declarations(source: &mut Source<'_>, root: &SyntaxNode) {
    let mut prior = None;
    let mut imported = false;

    for item in root.children() {
        if item.kind() == SyntaxKind::USE {
            imported = true;
        }

        let Some(module) = ast::Module::cast(item) else { continue };
        let Some(name) = module.name() else { continue };
        let attrs = module.attrs().map(|attr| compact(attr.syntax())).collect::<Vec<_>>();

        if module.item_list().is_some()
            || attrs
                .iter()
                .any(|s| s.starts_with("#[macro_use") || s.starts_with("#[rustfmt::skip"))
        {
            prior = None;

            continue;
        }

        let visibility = module.visibility().map(|v| compact(v.syntax()));
        let rank = match visibility.as_deref() {
            Some("pub") => 0,
            Some("pub(crate)") => 1,
            Some("pub(super)") => 2,
            Some(_) => 3,
            None => 4,
        };
        let key = (!attrs.is_empty(), attrs, rank, name.text().to_ascii_lowercase());

        if imported || prior.as_ref().is_some_and(|last| last > &key) {
            source.flag("modules.misordered_declarations", name.syntax());
        }

        prior = Some(key);
    }
}

fn entry(file: &str) -> bool {
    file.ends_with("/lib.rs")
        || file.ends_with("/main.rs")
        || file.split_once("/tests/").is_some_and(|(_, leaf)| !leaf.contains('/'))
}

fn exposed(
    info: &Facts,
    export: &Export,
    visible: &collections::BTreeMap<String, collections::BTreeSet<String>>,
) -> Vec<String> {
    if info.namespaces.contains(&export.path) {
        return vec![export.alias.clone()];
    }

    let Some((child, member)) = export.path.split_once("::") else { return vec![] };
    let Some(names) = info.children.get(child).and_then(|file| visible.get(file)) else {
        return vec![];
    };

    if member == "*" {
        names.iter().cloned().collect()
    } else if names.contains(member) {
        vec![export.alias.clone()]
    } else {
        vec![]
    }
}

fn facts(file: &str, root: &SyntaxNode, offset: usize, config: &Config) -> Facts {
    let mut result = Facts::default();

    if fixtures::calls(config) {
        result.providers = fixtures::Providers::collect(root, offset, setup::enabled(config));
    }

    let mut ambiguous = collections::BTreeSet::new();

    for module in root.children().filter_map(ast::Module::cast) {
        let Some(name) = module.name() else { continue };
        let name = name.text().to_owned();

        if config.get(contracts::HELPER).enabled
            && module.semicolon_token().is_some()
            && let Some(target) = child(file, &module, &name)
        {
            result.test_edges.push((target, contracts::test_scope(file, module.syntax())));
        }

        if conditional(module.syntax()) || !result.namespaces.insert(name.clone()) {
            ambiguous.insert(name);

            continue;
        }

        if module.visibility().is_some() {
            result.visible.insert(name.clone());
        }

        if module.semicolon_token().is_some() {
            result.facade = true;

            if let Some(target) = child(file, &module, &name) {
                result.children.insert(name, target);
            }
        }
    }

    for name in ambiguous {
        result.visible.remove(&name);
        result.children.remove(&name);
        result.namespaces.remove(&name);
    }

    for item in
        root.children().filter_map(ast::Use::cast).filter(|item| !conditional(item.syntax()))
    {
        for import in imports::leaves(&item) {
            let path = import.path.strip_prefix("self::").unwrap_or(&import.path);

            if item.visibility().is_some() {
                let span = import.node.text_range();

                result.exports.push(Export {
                    alias: import.alias,
                    path: path.to_owned(),
                    span: offset + usize::from(span.start())..offset + usize::from(span.end()),
                });
            } else if result.namespaces.contains(path) {
                result.namespaces.insert(import.alias);
            }
        }
    }

    result
}

pub(super) fn inspect(source: &mut Source<'_>, root: &SyntaxNode) -> Facts {
    let offset = source.text.len() - source.text.trim_start_matches('\u{feff}').len();
    let info = facts(source.path, root, offset, source.config);
    let library = path::Path::new(source.path).ends_with("src/lib.rs");

    if library || info.facade {
        declarations(source, root);
    }

    let integration = source.path.contains("/tests/")
        && !source.path.contains("/tests/fixtures/")
        && !source.path.contains("/src/tests/");
    let routing = library
        || (info.facade
            && !integration
            && !source.path.ends_with("/main.rs")
            && !source.path.contains("/src/bin/"));

    for node in root.children() {
        // A guard can change name resolution, but a guarded implementation still
        // belongs in a leaf on every platform where it is compiled.
        if routing && ast::Item::can_cast(node.kind()) && !routing_item(&node) {
            source.flag("modules.implementation_in_facade", &node);
        }

        if conditional(&node) {
            continue;
        }

        if library
            && let Some(item) = ast::Use::cast(node.clone())
            && item.visibility().is_some()
        {
            source.flag("modules.member_export_at_root", &node);
        }

        if routing
            && !library
            && !entry(source.path)
            && let Some(module) = ast::Module::cast(node.clone())
            && let Some(vis) = module.visibility()
        {
            source.flag("modules.namespace_export_in_facade", vis.syntax());
        }
    }

    info
}

fn load(base: &path::Path, file: &str, config: &Config) -> Option<Facts> {
    let path = base.join(file);

    if path.canonicalize().ok()? != path || !path.is_file() {
        return None;
    }

    let text = fs::read_to_string(path).ok()?;
    let rust = text.strip_prefix('\u{feff}').unwrap_or(&text);
    let parsed = SourceFile::parse(rust, Edition::Edition2024);

    parsed
        .errors()
        .is_empty()
        .then(|| facts(file, &parsed.syntax_node(), text.len() - rust.len(), config))
}

fn provider(index: &collections::BTreeMap<String, Facts>, file: &str, name: &str) -> Option<bool> {
    let mut info = index.get(file)?;
    let mut name = name;

    for _ in 0..=index.len() {
        let path = info.providers.target(name);

        if let Some((child, rest)) = path.split_once("::") {
            info = index.get(info.children.get(child)?)?;
            name = rest;
        } else {
            return info.providers.lookup(path);
        }
    }

    None
}

pub(super) fn resolve(
    base: &path::Path,
    config: &Config,
    files: &[String],
    selected: Vec<(String, String, Facts)>,
) -> Vec<Report> {
    let mut index = collections::BTreeMap::new();
    let mut texts = collections::BTreeMap::new();
    let mut pending = collections::BTreeSet::new();
    let mut visited: collections::BTreeSet<_> = files.iter().cloned().collect();

    for (path, text, info) in selected {
        pending.extend(info.children.values().cloned());
        texts.insert(path.clone(), text);
        index.insert(path, info);
    }

    while let Some(file) = pending.pop_first() {
        if !visited.insert(file.clone()) {
            continue;
        }

        if let Some(info) = load(base, &file, config) {
            pending.extend(info.children.values().cloned());
            index.insert(file, info);
        }
    }

    let mut visible: collections::BTreeMap<_, _> =
        index.iter().map(|(path, facts)| (path.clone(), facts.visible.clone())).collect();

    // A finite set of names can only grow. Cycles cannot introduce a namespace without
    // evidence from an actual module declaration or an explicit alias of one.
    loop {
        let mut changed = false;

        for (file, info) in &index {
            let exported: Vec<_> =
                info.exports.iter().flat_map(|export| exposed(info, export, &visible)).collect();
            let names = visible.entry(file.clone()).or_default();
            let before = names.len();

            names.extend(exported);
            changed |= names.len() != before;
        }

        if !changed {
            break;
        }
    }

    let mut setups = setup::Index::default();

    if setup::enabled(config) {
        for (file, info) in &index {
            setups.add(file, &info.providers.setup);

            for (name, child) in &info.children {
                setups.child(file, name, child);
            }
        }
    }

    let mut advice = setups.review(config, |file| texts.contains_key(file));
    let mut reports = vec![];
    let mut registry = contracts::Registry::default();
    let test_modules = test_files(&index);

    for (file, text) in &texts {
        let info = &index[file];
        let mut source = Source::new(file, text, config);

        if test_modules.contains(file.as_str()) {
            for span in &info.contracts.helpers {
                source.emit(
                    contracts::HELPER,
                    span.clone(),
                    rules::message(contracts::HELPER).into(),
                );
            }
        }

        registry.check(&mut source, &info.contracts);
        advice.emit(&mut source);
        info.providers.check(&mut source, |name| provider(&index, file, name));

        if entry(file) || !info.facade {
            reports.push(source.finish(false));

            continue;
        }

        for export in &info.exports {
            if !exposed(info, export, &visible).is_empty() {
                source.emit(
                    "modules.namespace_export_in_facade",
                    export.span.clone(),
                    rules::message("modules.namespace_export_in_facade").into(),
                );
            }
        }

        if !file.contains("/tests/")
            && !file.ends_with("/tests.rs")
            && info.children.values().any(|child| index.get(child).is_some_and(|item| item.facade))
        {
            source.emit(
                "modules.nested_facade",
                0..0,
                rules::message("modules.nested_facade").into(),
            );
        }

        reports.push(source.finish(false));
    }

    reports
}

fn routing_item(node: &SyntaxNode) -> bool {
    match node.kind() {
        SyntaxKind::MODULE | SyntaxKind::USE | SyntaxKind::EXTERN_CRATE => true,
        SyntaxKind::MACRO_CALL => {
            ast::MacroCall::cast(node.clone()).and_then(|call| call.path()).is_some_and(|path| {
                matches!(
                    compact(path.syntax()).as_str(),
                    "unused_deps" | "typhon_macros::unused_deps" | "::typhon_macros::unused_deps"
                )
            })
        }
        SyntaxKind::FN => {
            node.children().filter_map(ast::Attr::cast).filter_map(|attr| attr.path()).any(|path| {
                matches!(
                    compact(path.syntax()).as_str(),
                    "proc_macro" | "proc_macro_derive" | "proc_macro_attribute"
                )
            })
        }
        _ => false,
    }
}

// A file included by production code as well as tests is not a test-only module.
fn test_files(index: &collections::BTreeMap<String, Facts>) -> collections::BTreeSet<&str> {
    let mut parents = collections::BTreeMap::<&str, Vec<(&str, bool)>>::new();

    for (file, facts) in index {
        for (target, guarded) in &facts.test_edges {
            parents.entry(target).or_default().push((file, *guarded));
        }
    }

    let mut tests = collections::BTreeSet::new();

    loop {
        let before = tests.len();

        for (&file, edges) in &parents {
            if !entry(file)
                && edges.iter().all(|(parent, guarded)| *guarded || tests.contains(parent))
            {
                tests.insert(file);
            }
        }

        if before == tests.len() {
            return tests;
        }
    }
}
