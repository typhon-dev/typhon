//! Flatten grouped imports without losing visibility, aliases or authored token spans.

use std::collections;

use ra_ap_syntax::ast::{self, HasAttrs, HasName, HasVisibility};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::declarations::{compact, conditional};
use super::spacing::Gap;
use crate::report::Source;
use crate::rules::{IMPORT_GROUPS, UNUSED_DEPS};

pub(super) struct Import {
    pub(super) alias: String,
    pub(super) node: SyntaxNode,
    pub(super) path: String,
}

impl Import {
    fn dependency_marker(&self) -> bool {
        let name = self.path.trim_start_matches("::");

        if self.alias != "_" || name.contains("::") || matches!(name, "crate" | "super" | "self") {
            return false;
        }

        // Flattening `module::{self as _}` loses the qualification on the leaf.
        if self.node.first_token().is_some_and(|token| token.text() == "self") {
            return false;
        }

        self.path.starts_with("::") || name.starts_with(|ch: char| ch.is_lowercase() || ch == '_')
    }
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

// Even a conditional binding can make an apparent dependency a local name instead.
fn local_names(scope: &SyntaxNode) -> collections::BTreeSet<String> {
    let mut names = collections::BTreeSet::new();

    for node in scope.children() {
        if let Some(item) = ast::Use::cast(node.clone()) {
            names.extend(leaves(&item).into_iter().map(|import| import.alias));
        } else if let Some(name) = node.children().find_map(ast::Name::cast) {
            names.insert(name.text().to_owned());
        }
    }

    names
}

fn missing_separator(source: &Source<'_>, items: &[SyntaxNode], left: usize) -> bool {
    let Some(right) = items.get(left + 1) else { return false };
    let offset = usize::from(source.text.starts_with('\u{feff}')) * 3;

    items[left].kind() == SyntaxKind::USE
        && right.kind() == SyntaxKind::USE
        && Gap::between(source, &items[left], right, offset)
            .is_some_and(|gap| gap.breaks(source) != 2)
}

fn scope_imports(source: &mut Source<'_>, scope: &SyntaxNode) {
    let mut groups = collections::BTreeMap::new();
    let items = scope.children().collect::<Vec<_>>();
    let mut locals = None;

    for (index, node) in items.iter().enumerate() {
        let Some(item) = ast::Use::cast(node.clone()) else { continue };
        let imports = leaves(&item);

        // Diagnose the first marker per use item, even when rustfmt skips it. Never
        // recommend both a macro and an attributed use block for the same item.
        if item.visibility().is_none()
            && let Some(marker) = imports.iter().find(|import| {
                import.dependency_marker()
                    && (import.path.starts_with("::")
                        || !locals.get_or_insert_with(|| local_names(scope)).contains(&import.path))
            })
        {
            source.flag(UNUSED_DEPS, &marker.node);

            continue;
        }

        let attributes = item.attrs().map(|attr| compact(attr.syntax())).collect::<Vec<_>>();
        let visibility = item.visibility().map(|v| compact(v.syntax()));

        if attributes.is_empty()
            || attributes
                .iter()
                .any(|attr| attr.contains("rustfmt::skip") || attr.starts_with("#[macro_use"))
        {
            continue;
        }

        let modules = imports
            .iter()
            .filter_map(|import| import.path.rsplit_once("::").map(|(module, _)| module.to_owned()))
            .collect::<Vec<_>>();
        let (positions, seen, duplicate) = groups
            .entry((attributes, visibility))
            .or_insert_with(|| (vec![], collections::BTreeSet::new(), None));

        if duplicate.is_none() && modules.iter().any(|name| seen.contains(name)) {
            *duplicate = Some(index);
        }

        positions.push(index);
        seen.extend(modules);
    }

    for (positions, _, duplicate) in groups.values() {
        let split = positions.windows(2).find(|pair| pair[1] != pair[0] + 1);

        // One structural recommendation covers both edges and any interrupted runs.
        if let Some(at) = duplicate.or_else(|| split.map(|pair| pair[1]))
            && source.config.get("imports.split_attributed_imports").enabled
        {
            source.flag("imports.split_attributed_imports", &items[at]);

            continue;
        }

        if !source.config.get(IMPORT_GROUPS).enabled {
            continue;
        }

        for run in positions.chunk_by(|left, right| *left + 1 == *right) {
            let [first, .., last] = run else { continue };

            if (*first > 0 && missing_separator(source, &items, first - 1))
                || missing_separator(source, &items, *last)
            {
                source.flag(IMPORT_GROUPS, &items[*first]);

                break;
            }
        }
    }
}
