//! Associate implementation blocks with unique local owners and compare method shapes.

use std::collections;

use ra_ap_syntax::ast::{self, HasGenericArgs, HasGenericParams, HasName};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::declarations::{compact, conditional, guards, role};
use super::imports;
use crate::report::Source;

pub(super) fn clusters(source: &mut Source<'_>, scope: &SyntaxNode) {
    let mut owners = collections::BTreeMap::new();
    let mut seen = collections::BTreeSet::new();
    let mut previous: Option<(usize, Option<String>)> = None;
    let mut uncertain = vec![];

    for (index, node) in scope.children().enumerate() {
        if matches!(
            node.kind(),
            SyntaxKind::STRUCT | SyntaxKind::UNION | SyntaxKind::ENUM | SyntaxKind::TRAIT
        ) && let Some(name) = node.children().find_map(ast::Name::cast)
        {
            owners
                .entry(name.text().to_string())
                .and_modify(|entry| *entry = None)
                .or_insert_with(|| (!conditional(&node)).then_some(index));
        }
    }

    for (index, node) in scope.children().enumerate() {
        let Some(block) = ast::Impl::cast(node.clone()) else {
            previous = None;
            uncertain.clear();

            continue;
        };
        let Some(target) = block.self_ty() else { continue };
        let candidates = owner_candidates(&block, &owners);

        if conditional(&node) {
            previous = None;
            uncertain = candidates;

            continue;
        }

        let trait_type = block.trait_();
        let key = identity(&block);

        if !seen.insert(key) {
            source.flag("implementations.duplicate_impl", target.syntax());
        }

        // An ambiguous block interrupts ordering, but may still belong to the
        // next block's cluster. It is not evidence of a gap in that cluster.
        let &[Some(owner)] = candidates.as_slice() else {
            previous = None;
            uncertain = candidates;

            continue;
        };
        let name = trait_type.as_ref().and_then(type_name);
        let id = "implementations.misordered_impls";

        if let Some((last, prior)) = &previous
            && *last == owner
        {
            if inverted(source, id, prior.as_deref(), name.as_deref()) {
                source.flag(id, target.syntax());
            }
        } else if index != owner + 1 && !uncertain.contains(&Some(owner)) {
            source.flag("implementations.detached_impl", target.syntax());
        }

        uncertain.clear();
        previous = Some((owner, name));
    }
}

// Canonicalize type and lifetime parameters by position, never qualified members.
// Keep all bounds, where clauses and concrete arguments in the comparison key.
fn identity(block: &ast::Impl) -> Vec<String> {
    let parameters: collections::BTreeMap<_, _> = block
        .generic_param_list()
        .into_iter()
        .flat_map(|list| list.generic_params())
        .enumerate()
        .filter_map(|(index, param)| match param {
            ast::GenericParam::TypeParam(ty) => {
                Some((ty.name()?.text().to_string(), format!("#{index}")))
            }
            ast::GenericParam::LifetimeParam(param) => Some((
                param.lifetime()?.lifetime_ident_token()?.text().to_owned(),
                format!("'#{index}"),
            )),
            ast::GenericParam::ConstParam(_) => None,
        })
        .collect();

    block
        .syntax()
        .descendants_with_tokens()
        .skip_while(|part| part.kind() != SyntaxKind::IMPL_KW)
        .take_while(|part| part.kind() != SyntaxKind::ASSOC_ITEM_LIST)
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| {
            let Some(replacement) = parameters.get(token.text()) else {
                return token.text().to_owned();
            };

            if token.parent().is_some_and(|parent| parent.kind() == SyntaxKind::LIFETIME) {
                return replacement.clone();
            }

            if let Some(parent) = token.parent().and_then(|name| name.parent())
                && (parent.kind() == SyntaxKind::TYPE_PARAM
                    || ast::PathSegment::cast(parent)
                        .and_then(|segment| segment.syntax().parent().and_then(ast::Path::cast))
                        .and_then(|path| unqualified_name(&path))
                        .is_some())
            {
                return replacement.clone();
            }

            token.text().to_owned()
        })
        .collect()
}

fn inverted(source: &Source<'_>, id: &str, prior: Option<&str>, next: Option<&str>) -> bool {
    match (prior, next) {
        (Some(_), None) => true,
        (Some(left), Some(right)) => source.config.get(id).inverted(left, right),
        _ => false,
    }
}

fn method_kind(function: &ast::Fn, shadowed: &collections::BTreeSet<String>) -> Option<usize> {
    if function.param_list()?.self_param().is_some() {
        return Some(1);
    }

    let Some(mut ty) = function.ret_type().and_then(|ret| ret.ty()) else { return Some(2) };

    loop {
        let ast::Type::PathType(path) = ty else { return Some(2) };
        let path = path.path()?;
        let segment = path.segment()?;
        let name = segment.name_ref()?.text().to_string();

        if name == "Self" {
            return Some(0);
        }

        if !matches!(name.as_str(), "Box" | "Rc" | "Arc" | "Option" | "Result" | "Pin") {
            return Some(2);
        }

        if path.qualifier().is_none()
            && (shadowed.contains(&name)
                || shadowed.contains("*")
                || matches!(name.as_str(), "Arc" | "Rc" | "Pin")
                    && !shadowed.contains(&format!("std::{name}")))
        {
            return None;
        }

        if let Some(prefix) = path.qualifier()
            && !matches!(
                compact(prefix.syntax()).as_str(),
                "std::boxed"
                    | "std::sync"
                    | "std::rc"
                    | "std::option"
                    | "std::result"
                    | "std::pin"
                    | "core::pin"
                    | "alloc::boxed"
            )
        {
            return None;
        }

        let ast::GenericArg::TypeArg(inner) = segment.generic_arg_list()?.generic_args().next()?
        else {
            return None;
        };

        ty = inner.ty()?;
    }
}

pub(super) fn methods(
    source: &mut Source<'_>,
    scope: &SyntaxNode,
    shadowed: &collections::BTreeSet<String>,
) {
    let mut previous: Option<(_, usize, String, Vec<String>)> = None;
    let id = "method_ordering.misordered_kinds";
    let aliases = scope
        .ancestors()
        .find(|n| matches!(n.kind(), SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST))
        .map_or_else(collections::BTreeMap::new, |n| imports::aliases(&n));

    for function in scope.children().filter_map(ast::Fn::cast) {
        let Some(name) = function.name() else { continue };
        let Some(guard) = guards(function.syntax()) else {
            previous = None;

            continue;
        };
        let Some(current) = role(source, &function, id, &aliases) else {
            previous = None;

            continue;
        };
        let Some(kind) = method_kind(&function, shadowed) else {
            previous = None;

            continue;
        };
        let names = [
            "method_ordering.misordered_constructors",
            "method_ordering.misordered_instance_methods",
            "method_ordering.misordered_associated_functions",
        ][kind];

        if let Some((last, category, text, before)) = &previous
            && *before == guard
        {
            if (current, kind) < (*last, *category) {
                source.flag(id, name.syntax());
            } else if (current, kind) == (*last, *category)
                && source.config.get(names).inverted(text, name.text())
            {
                source.flag(names, name.syntax());
            }
        }

        previous = Some((current, kind, name.text().to_string(), guard));
    }
}

fn owner_candidates(
    block: &ast::Impl,
    owners: &collections::BTreeMap<String, Option<usize>>,
) -> Vec<Option<usize>> {
    let mut matches = vec![];
    let parameters = block
        .generic_param_list()
        .into_iter()
        .flat_map(|list| list.generic_params())
        .filter_map(|param| match param {
            ast::GenericParam::TypeParam(ty) => Some(ty.name()?.text().to_string()),
            _ => None,
        })
        .collect::<collections::BTreeSet<_>>();

    for ty in block.self_ty().into_iter().chain(block.trait_()) {
        for path in
            ty.syntax().descendants().filter_map(ast::PathType::cast).filter_map(|t| t.path())
        {
            if let Some(name) = unqualified_name(&path)
                && let Some(index) = owners.get(name.text())
                && !parameters.contains(name.text())
            {
                matches.push(*index);
            }
        }
    }

    matches.sort_unstable();
    matches.dedup();

    matches
}

fn type_name(ty: &ast::Type) -> Option<String> {
    let ast::Type::PathType(ty) = ty else { return None };

    Some(ty.path()?.segment()?.name_ref()?.text().to_string())
}

fn unqualified_name(path: &ast::Path) -> Option<ast::NameRef> {
    path.as_single_segment().filter(|segment| segment.coloncolon_token().is_none())?.name_ref()
}
