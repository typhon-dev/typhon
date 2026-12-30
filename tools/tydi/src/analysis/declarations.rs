//! Compare local declaration groups and classify calls using syntax, not string searches.

use std::collections;

use ra_ap_syntax::ast::{self, HasArgList, HasAttrs, HasName};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::{implementations, imports};
use crate::report::Source;
use crate::rules;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Role {
    Fixture = 1,
    Ordinary = 0,
    Parameterized = 3,
    Test = 2,
}

pub(super) fn compact(node: &SyntaxNode) -> String {
    node.descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|it| !it.kind().is_trivia())
        .map(|it| it.text().to_owned())
        .collect()
}

pub(super) fn conditional(node: &SyntaxNode) -> bool {
    node.children()
        .filter_map(ast::Attr::cast)
        .any(|attr| matches!(attr.meta(), Some(ast::Meta::CfgAttrMeta(_) | ast::Meta::CfgMeta(_))))
}

// Compare conditional siblings only when their guards match exactly. A cfg_attr may
// change the role itself, so it remains an ordering barrier.
pub(super) fn guards(node: &SyntaxNode) -> Option<Vec<String>> {
    let mut guards = vec![];

    for attr in node.children().filter_map(ast::Attr::cast) {
        match attr.meta()? {
            ast::Meta::CfgMeta(meta) => guards.push(compact(meta.syntax())),
            ast::Meta::CfgAttrMeta(_) => return None,
            _ => {}
        }
    }

    Some(guards)
}

fn import_name(
    root: &SyntaxNode,
    tree: &ast::UseTree,
    path: &ast::Path,
    segment: &ast::PathSegment,
) -> String {
    let name = compact(segment.syntax());

    if matches!(
        compact(path.syntax()).as_str(),
        "std::pin::Pin"
            | "core::pin::Pin"
            | "std::sync::Arc"
            | "std::rc::Rc"
            | "std::vec::Vec"
            | "std::boxed::Box"
    ) && tree.rename().is_none()
        && tree
            .syntax()
            .parent()
            .is_some_and(|item| !conditional(&item) && item.parent().as_ref() == Some(root))
    {
        format!("std::{name}")
    } else {
        name
    }
}

fn lifetime(source: &mut Source<'_>, node: &SyntaxNode) {
    if let Some(name) = ast::LifetimeParam::cast(node.clone()).and_then(|p| p.lifetime()) {
        let text = name.syntax().text().to_string();

        if text.chars().count() == 2 && text != "'_" {
            source.flag("conventions.single_character_lifetime", name.syntax());
        }
    }
}

pub(super) fn lint(source: &mut Source<'_>, root: &SyntaxNode) {
    if source.path.ends_with("/mod.rs") || source.path == "mod.rs" {
        let id = "modules.legacy_mod_file";

        source.emit(id, 0..0, rules::message(id).into());
    }

    let shadowed = shadowed_names(root);

    for node in root.descendants() {
        match node.kind() {
            SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST => {
                ordering(source, &node, false);
                implementations::clusters(source, &node);
            }
            SyntaxKind::ASSOC_ITEM_LIST
                if node.parent().is_some_and(|parent| parent.kind() == SyntaxKind::TRAIT) =>
            {
                ordering(source, &node, true);
            }
            SyntaxKind::ASSOC_ITEM_LIST => implementations::methods(source, &node, &shadowed),
            SyntaxKind::MODULE => module_name(source, &node),
            SyntaxKind::LIFETIME_PARAM => lifetime(source, &node),
            SyntaxKind::CALL_EXPR => vector(source, &node, &shadowed),
            _ => {}
        }
    }
}

// With `test` false, can this predicate have the requested value? Treat platform
// and feature flags as independent. Abstain on unsupported or deeply nested cfgs.
pub(super) fn matches_production(predicate: ast::CfgPredicate, wanted: bool, depth: u8) -> bool {
    if depth == 0 {
        return false;
    }

    match predicate {
        ast::CfgPredicate::CfgAtom(atom) => match compact(atom.syntax()).as_str() {
            "test" | "false" => !wanted,
            "true" => wanted,
            _ => true,
        },
        ast::CfgPredicate::CfgComposite(group) => {
            let Some(keyword) = group.keyword() else { return false };
            let mut children = group.cfg_predicates();

            match (keyword.text(), wanted) {
                ("not", _) => children.next().is_some_and(|child| {
                    children.next().is_none() && matches_production(child, !wanted, depth - 1)
                }),
                ("all", true) | ("any", false) => {
                    children.all(|child| matches_production(child, wanted, depth - 1))
                }
                ("any", true) | ("all", false) => {
                    children.any(|child| matches_production(child, wanted, depth - 1))
                }
                _ => false,
            }
        }
    }
}

fn module_name(source: &mut Source<'_>, node: &SyntaxNode) {
    let Some(module) = ast::Module::cast(node.clone()) else { return };
    let Some(name) = module.name() else { return };
    let Some((_, file)) = source.path.rsplit_once("/src/") else { return };
    let child = module.semicolon_token().is_some();
    let test_file = file.starts_with("tests/") || file.ends_with("/tests.rs");

    if child && test_file {
        source.flag("modules.nested_test_module", name.syntax());
    }

    if test_file || file == "tests.rs" {
        return;
    }

    if name.text() == "tests"
        && node.ancestors().flat_map(|parent| parent.children()).filter_map(ast::Attr::cast).all(
            |attr| match attr.meta() {
                Some(ast::Meta::CfgAttrMeta(_)) => false,
                Some(ast::Meta::CfgMeta(meta)) => meta
                    .cfg_predicate()
                    .is_some_and(|predicate| matches_production(predicate, true, 64)),
                _ => true,
            },
        )
    {
        source.flag("modules.ungated_test_module", name.syntax());
    }

    if child
        && name.text().ends_with("_tests")
        && module.attrs().any(|attr| compact(attr.syntax()) == "#[cfg(test)]")
    {
        source.flag("modules.invalid_test_module_name", name.syntax());
    }
}

fn ordering(source: &mut Source<'_>, scope: &SyntaxNode, in_trait: bool) {
    let aliases = imports::aliases(scope);
    let mut previous: Option<(u8, SyntaxKind, String, Vec<String>)> = None;

    for item in scope.children() {
        if item.kind() == SyntaxKind::IMPL {
            continue;
        }

        let Some(guard) = guards(&item) else {
            previous = None;

            continue;
        };
        let Some((rank, name)) = rank(source, &item, in_trait, &aliases) else {
            previous = None;

            continue;
        };
        let id = "declarations.misordered_group_members";
        let group_id = if in_trait { id } else { "declarations.misgrouped_declarations" };

        if let Some((prior, kind, text, last)) = &previous
            && *last == guard
        {
            if rank < *prior {
                source.flag(group_id, name.syntax());
            } else if rank == *prior
                && (*kind == item.kind() || rank == 0)
                && source.config.get(id).inverted(text, name.text())
            {
                source.flag(id, name.syntax());
            }
        }

        previous = Some((rank, item.kind(), name.text().to_string(), guard));
    }
}

fn rank(
    source: &mut Source<'_>,
    node: &SyntaxNode,
    in_trait: bool,
    aliases: &collections::BTreeMap<String, String>,
) -> Option<(u8, ast::Name)> {
    let rank = match node.kind() {
        SyntaxKind::CONST | SyntaxKind::STATIC => 0,
        SyntaxKind::TRAIT => 1,
        SyntaxKind::ENUM => 2,
        SyntaxKind::STRUCT => 3,
        SyntaxKind::TYPE_ALIAS | SyntaxKind::UNION => 4,
        SyntaxKind::FN if in_trait => 5,
        SyntaxKind::FN => {
            5 + role(
                source,
                &ast::Fn::cast(node.clone())?,
                "declarations.misgrouped_declarations",
                aliases,
            )? as u8
        }
        _ => return None,
    };

    Some((rank, node.children().find_map(ast::Name::cast)?))
}

pub(super) fn role(
    source: &mut Source<'_>,
    function: &ast::Fn,
    id: &'static str,
    aliases: &collections::BTreeMap<String, String>,
) -> Option<Role> {
    let mut role = Role::Ordinary;

    for attr in function.attrs() {
        let Some(path) = attr.path() else { continue };
        let text = compact(path.syntax());
        let next = match aliases.get(&text).unwrap_or(&text).as_str() {
            "test" | "tokio::test" => Role::Test,
            "rstest::fixture" => Role::Fixture,
            "rstest::rstest" => Role::Parameterized,
            "rstest" | "fixture" => return None,
            _ => continue,
        };

        if role != Role::Ordinary && role != next && [role, next].contains(&Role::Fixture) {
            source.flag(id, attr.syntax());

            return None;
        }

        role = role.max(next);
    }

    Some(role)
}

// Over-approximate shadowing: unresolved aliases and wildcard imports must not turn a
// custom Vec or an owning wrapper into an assumed prelude binding.
fn shadowed_names(root: &SyntaxNode) -> collections::BTreeSet<String> {
    let mut names = collections::BTreeSet::new();

    for node in root.descendants() {
        if let Some(name) = ast::Name::cast(node.clone()) {
            names.insert(name.text().to_string());
        } else if let Some(tree) = ast::UseTree::cast(node) {
            if tree.star_token().is_some() {
                names.insert("*".into());
            } else if tree.use_tree_list().is_none()
                && let Some(path) = tree.path()
                && let Some(segment) = path.segment()
            {
                names.insert(import_name(root, &tree, &path, &segment));
            }
        }
    }

    names
}

pub(super) fn test_function(function: &ast::Fn) -> bool {
    function.attrs().filter_map(|attr| attr.path()).any(|path| {
        matches!(compact(path.syntax()).as_str(), "test" | "tokio::test" | "rstest::rstest")
    })
}

fn vector(source: &mut Source<'_>, node: &SyntaxNode, shadowed: &collections::BTreeSet<String>) {
    let Some(call) = ast::CallExpr::cast(node.clone()) else { return };
    let Some(ast::Expr::PathExpr(callee)) = call.expr() else { return };
    let Some(path) = callee.path() else { return };

    if call.arg_list().is_none_or(|args| args.args().next().is_some()) {
        return;
    }

    let parts: Vec<_> =
        path.segments().filter_map(|s| s.name_ref().map(|name| name.text().to_string())).collect();
    let standard = parts == ["Vec", "new"] && !shadowed.contains("Vec") && !shadowed.contains("*")
        || parts == ["std", "vec", "Vec", "new"] && !shadowed.contains("std")
        || parts == ["alloc", "vec", "Vec", "new"] && !shadowed.contains("alloc");

    if standard && !path.syntax().text().to_string().starts_with('<') {
        source.flag("conventions.empty_vec_constructor", callee.syntax());
    }
}
