//! Flatten grouped imports without losing visibility, aliases or authored token spans.

use std::collections;

use ra_ap_syntax::ast::{self, HasAttrs, HasName, HasVisibility};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::declarations::{compact, conditional};
use crate::report::Source;

pub(super) struct Import {
    pub(super) alias: String,
    pub(super) node: SyntaxNode,
    pub(super) path: String,
}

pub(super) fn aliases(scope: &SyntaxNode) -> collections::BTreeMap<String, String> {
    let mut names = collections::BTreeMap::new();
    let mut seen = collections::BTreeSet::new();

    for item in scope.children().filter_map(ast::Use::cast) {
        for import in leaves(&item) {
            if seen.insert(import.alias.clone()) && !conditional(item.syntax()) {
                names.insert(import.alias, import.path);
            } else {
                names.remove(&import.alias);
            }
        }
    }

    names
}

fn flatten(tree: &ast::UseTree, prefix: &str, out: &mut Vec<Import>) {
    let part = tree.path().map_or_else(String::new, |path| compact(path.syntax()));

    let mut path = match part.as_str() {
        "self" | "" => prefix.to_owned(),
        _ if prefix.is_empty() => part,
        _ => format!("{prefix}::{part}"),
    };

    if let Some(list) = tree.use_tree_list() {
        for child in list.use_trees() {
            flatten(&child, &path, out);
        }

        return;
    }

    if tree.star_token().is_some() {
        path.push_str("::*");
    }

    let alias = tree.rename().map_or_else(
        || path.rsplit("::").next().unwrap_or_default().to_owned(),
        |name| name.name().map_or_else(|| "_".into(), |name| name.text().to_owned()),
    );

    out.push(Import { alias, node: tree.syntax().clone(), path });
}

pub(super) fn leaves(item: &ast::Use) -> Vec<Import> {
    let mut imports = vec![];

    if let Some(tree) = item.use_tree() {
        flatten(&tree, "", &mut imports);
    }

    imports
}

pub(super) fn lint(source: &mut Source<'_>, root: &SyntaxNode) {
    for scope in root.descendants().filter(|node| {
        matches!(
            node.kind(),
            SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST | SyntaxKind::STMT_LIST
        )
    }) {
        scope_imports(source, &scope);
    }
}

fn members(source: &mut Source<'_>, imports: &[Import]) {
    let designated = source
        .config
        .get("imports.qualified_macros")
        .settings
        .as_ref()
        .and_then(|s| s.paths.as_ref());

    for import in imports {
        let path = import.path.trim_start_matches("::");

        if path.starts_with("std::")
            && path.matches("::").count() >= 2
            && import.alias != "_"
            && path.rsplit("::").next().is_some_and(|member| member.starts_with(char::is_uppercase))
        {
            source.flag("imports.stdlib_imports", &import.node);
        }

        if designated.is_some_and(|paths| paths.iter().any(|target| target == path)) {
            source.flag("imports.qualified_macros", &import.node);
        }
    }
}

fn scope_imports(source: &mut Source<'_>, scope: &SyntaxNode) {
    let mut groups = collections::BTreeMap::new();

    for (index, item) in scope
        .children()
        .enumerate()
        .filter_map(|(i, node)| ast::Use::cast(node).map(|item| (i, item)))
    {
        let imports = leaves(&item);
        let attributes = item.attrs().map(|attr| compact(attr.syntax())).collect::<Vec<_>>();
        let visibility = item.visibility().map(|v| compact(v.syntax()));

        let marker =
            imports.len() == 1 && imports[0].alias == "_" && !imports[0].path.contains("::");

        members(source, &imports);

        if !marker && attributes.is_empty() {
            continue;
        }

        let modules = imports
            .iter()
            .filter_map(|import| import.path.rsplit_once("::").map(|(module, _)| module.to_owned()))
            .collect::<Vec<_>>();

        let group =
            groups.entry((attributes, visibility, marker)).or_insert_with(|| (index, vec![]));

        if index > group.0 + 1 || modules.iter().any(|name| group.1.contains(name)) {
            source.flag("imports.attributed_imports", item.syntax());
        }

        group.0 = index;
        group.1.extend(modules);
    }
}
