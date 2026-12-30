//! Check fixture return types without guessing identity from a shared final path segment.

use std::{collections, ops};

use heck::ToSnakeCase as _;
use ra_ap_syntax::ast::{self, HasAttrs, HasGenericArgs, HasGenericParams, HasName};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::declarations::{compact, conditional, matches_production, test_function};
use super::imports;
use crate::config::Config;
use crate::report::Source;

pub(super) const DUPLICATE: &str = "fixtures.duplicate_provider";
pub(super) const HELPER: &str = "tests.standalone_helper";
const NAME: &str = "fixtures.noncanonical_provider_name";
const SUFFIX: &str = "fixtures.missing_struct_suffix";
const UNNAMED: &str = "fixtures.unnamed_return_type";

enum Shape {
    Named(Returned),
    Unnamed,
}

/// Keep syntax nodes thread-local. Only the identity and original name range cross workers.
#[derive(Default)]
pub(super) struct File {
    pub(super) helpers: Vec<ops::Range<usize>>,
    providers: Vec<Provider>,
}

struct Provider {
    identity: String,
    local_scope: Option<usize>,
    span: ops::Range<usize>,
}

#[derive(Default)]
pub(super) struct Registry {
    first: collections::BTreeMap<(String, Option<usize>, String), String>,
}

impl Registry {
    pub(super) fn check(&mut self, source: &mut Source<'_>, contracts: &File) {
        for provider in &contracts.providers {
            let file = source.path;
            let origin = if provider.local_scope.is_some() { file } else { package_scope(file) };
            let key = (origin.to_owned(), provider.local_scope, provider.identity.clone());
            let line = source.text[..provider.span.start].split('\n').count();

            match self.first.entry(key) {
                collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(format!("{file}:{line}"));
                }
                collections::btree_map::Entry::Occupied(entry) => source.emit(
                    DUPLICATE,
                    provider.span.clone(),
                    format!("Parameterize the existing provider at {} instead.", entry.get()),
                ),
            }
        }
    }
}

struct Returned {
    identity: String,
    local_scope: Option<usize>,
    name: String,
    structure: Option<ast::Name>,
}

/// Resolve local aliases before stripping known ownership and synchronization layers.
#[derive(Default)]
pub(super) struct Scope {
    aliases: collections::BTreeMap<String, ast::Type>,
    ambiguous: collections::BTreeSet<String>,
    bindings: collections::BTreeMap<String, String>,
    local: collections::BTreeMap<String, ast::Name>,
    reported: collections::BTreeSet<String>,
}

impl Scope {
    pub(super) fn new(scope: &SyntaxNode) -> Self {
        let mut result = Self::default();
        let mut seen = collections::BTreeSet::new();

        for node in scope.children() {
            result.bind(&node, &mut seen);
        }

        result
    }

    fn bind(&mut self, node: &SyntaxNode, seen: &mut collections::BTreeSet<String>) {
        if let Some(item) = ast::Use::cast(node.clone()) {
            self.bind_imports(&item, seen);

            return;
        }

        if !matches!(
            node.kind(),
            SyntaxKind::STRUCT
                | SyntaxKind::ENUM
                | SyntaxKind::TYPE_ALIAS
                | SyntaxKind::MODULE
                | SyntaxKind::UNION
        ) {
            return;
        }

        let Some(name) = node.children().find_map(ast::Name::cast) else { return };
        let key = name.text().to_owned();

        if conditional(node) || !seen.insert(key.clone()) {
            self.ambiguous.insert(key);
        } else if let Some(alias) = ast::TypeAlias::cast(node.clone()) {
            if let Some(ty) = alias.ty().filter(|_| alias.generic_param_list().is_none()) {
                self.aliases.insert(key, ty);
            } else {
                self.ambiguous.insert(key);
            }
        } else {
            self.local.insert(key, name);
        }
    }

    fn bind_imports(&mut self, item: &ast::Use, seen: &mut collections::BTreeSet<String>) {
        for import in imports::leaves(item) {
            if conditional(item.syntax()) || !seen.insert(import.alias.clone()) {
                self.ambiguous.insert(import.alias);
            } else {
                self.bindings.insert(import.alias, import.path);
            }
        }
    }

    pub(super) fn check(
        &mut self,
        source: &mut Source<'_>,
        function: &ast::Fn,
        contracts: &mut File,
    ) {
        let Some(name) = function.name() else { return };
        let Some(ty) = function.ret_type().and_then(|ret| ret.ty()) else {
            source.flag(UNNAMED, name.syntax());

            return;
        };
        let returned = match self.resolve(&ty, 0) {
            Some(Shape::Named(value)) => value,
            Some(Shape::Unnamed) => {
                source.flag(UNNAMED, ty.syntax());

                return;
            }
            None => {
                source.limitation(&format!(
                    "could not resolve the return type of provider `{}`",
                    name.text()
                ));

                return;
            }
        };
        let stem = returned.name.strip_suffix("Fixture").unwrap_or(&returned.name);
        let expected = stem.to_snake_case();
        let range = name.syntax().text_range();
        let offset = usize::from(source.text.starts_with('\u{feff}')) * 3;
        let span = offset + usize::from(range.start())..offset + usize::from(range.end());

        if name.text().trim_start_matches("r#") != expected && !expected.is_empty() {
            source.emit(
                NAME,
                span.clone(),
                format!("Name this provider `{expected}` after its return type."),
            );
        }

        if let Some(structure) = returned.structure
            && !returned.name.ends_with("Fixture")
            && self.reported.insert(returned.name)
            && test_scope(source.path, structure.syntax())
        {
            source.flag(SUFFIX, structure.syntax());
        }

        if source.config.get(DUPLICATE).enabled
            && !function.syntax().ancestors().any(|node| {
                node.children().filter_map(ast::Attr::cast).any(|attr| {
                    matches!(attr.meta(), Some(ast::Meta::CfgMeta(_) | ast::Meta::CfgAttrMeta(_)))
                        && compact(attr.syntax()) != "#[cfg(test)]"
                })
            })
        {
            contracts.providers.push(Provider {
                identity: returned.identity,
                local_scope: returned.local_scope,
                span,
            });
        }
    }

    // Distinguish an unresolved type from a known non-nominal return shape.
    fn resolve(&self, ty: &ast::Type, depth: usize) -> Option<Shape> {
        if depth > 64 {
            return None;
        }

        let path = match ty {
            ast::Type::RefType(reference) => return self.resolve(&reference.ty()?, depth + 1),
            ast::Type::ParenType(paren) => return self.resolve(&paren.ty()?, depth + 1),
            ast::Type::PathType(named) => named.path()?,
            ast::Type::MacroType(_) | ast::Type::InferType(_) => return None,
            _ => return Some(Shape::Unnamed),
        };
        let mut parts = path
            .segments()
            .map(|part| part.name_ref().map(|name| name.text().to_owned()))
            .collect::<Option<Vec<_>>>()?;
        let head = parts.first()?;

        if self.ambiguous.contains(head) {
            return None;
        }

        if parts.len() == 1
            && let Some(alias) = self.aliases.get(head)
        {
            return self.resolve(alias, depth + 1);
        }

        let local = self.local.get(head);

        if let Some(binding) = self.bindings.get(head) {
            parts[0].clone_from(binding);
        } else if local.is_none() && self.bindings.contains_key("*") && parts.len() == 1 {
            return None;
        }

        let qualified = parts.join("::");
        let name = qualified.rsplit("::").next()?.trim_start_matches("r#");
        let args = path.segment()?.generic_arg_list();

        if local.is_none() && transparent(&qualified) {
            let inner = args?.generic_args().find_map(|arg| match arg {
                ast::GenericArg::TypeArg(value) => value.ty(),
                _ => None,
            })?;

            return self.resolve(&inner, depth + 1);
        }

        if local.is_none() && collection(&qualified) {
            return Some(Shape::Unnamed);
        }

        // A generic argument can have different bindings in two modules. Likewise, two
        // integration targets in the same package have independent crate roots.
        let local_scope = if local.is_some()
            || args.as_ref().is_some_and(|list| {
                list.generic_args().any(|arg| !matches!(arg, ast::GenericArg::LifetimeArg(_)))
            })
            || qualified.starts_with("crate::")
            || !qualified.contains("::")
            || qualified.starts_with("super::")
            || qualified.starts_with("self::")
        {
            let scope = ty.syntax().ancestors().find(|node| {
                matches!(node.kind(), SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST)
            })?;

            Some(usize::from(scope.text_range().start()))
        } else {
            None
        };
        let arguments = args
            .into_iter()
            .flat_map(|list| list.generic_args())
            .filter(|arg| !matches!(arg, ast::GenericArg::LifetimeArg(_)))
            .map(|arg| compact(arg.syntax()))
            .collect::<Vec<_>>()
            .join(",");
        let structure = local
            .filter(|item| {
                parts.len() == 1
                    && item
                        .syntax()
                        .parent()
                        .is_some_and(|owner| ast::Struct::can_cast(owner.kind()))
            })
            .cloned();

        Some(Shape::Named(Returned {
            identity: format!("{qualified}<{arguments}>"),
            local_scope,
            name: name.to_owned(),
            structure,
        }))
    }
}

fn collection(path: &str) -> bool {
    let leaf = path
        .strip_prefix("std::collections::")
        .or_else(|| path.strip_prefix("alloc::collections::"))
        .unwrap_or(path);

    matches!(
        leaf,
        "Vec"
            | "std::vec::Vec"
            | "alloc::vec::Vec"
            | "HashMap"
            | "HashSet"
            | "VecDeque"
            | "BTreeMap"
            | "BTreeSet"
            | "LinkedList"
            | "BinaryHeap"
    )
}

pub(super) fn enabled(config: &Config) -> bool {
    [DUPLICATE, NAME, SUFFIX, UNNAMED].iter().any(|id| config.get(id).enabled)
}

pub(super) fn helper(source: &mut Source<'_>, function: &ast::Fn, contracts: &mut File) {
    let Some(name) = function.name() else { return };

    // A conditional test attribute is not evidence of an ordinary helper.
    if function
        .attrs()
        .flat_map(|attr| attr.syntax().descendants().filter_map(ast::Meta::cast))
        .filter_map(|meta| meta.path())
        .any(|path| matches!(compact(path.syntax()).as_str(), "test" | "tokio::test"))
    {
        return;
    }

    if test_scope(source.path, function.syntax())
        || function
            .syntax()
            .ancestors()
            .skip(1)
            .filter_map(ast::Fn::cast)
            .any(|parent| test_function(&parent))
    {
        source.flag(HELPER, name.syntax());
    } else {
        let offset = usize::from(source.text.starts_with('\u{feff}')) * 3;
        let span = name.syntax().text_range();

        contracts
            .helpers
            .push(offset + usize::from(span.start())..offset + usize::from(span.end()));
    }
}

fn package_scope(file: &str) -> &str {
    for dir in ["src/", "tests/"] {
        if file.starts_with(dir) {
            return dir;
        }

        if let Some((prefix, _)) = file.split_once(&format!("/{dir}")) {
            return &file[..=prefix.len() + dir.len()];
        }
    }

    file
}

fn test_guard(attr: &ast::Attr) -> bool {
    let Some(ast::Meta::CfgMeta(meta)) = attr.meta() else { return false };

    meta.cfg_predicate().is_some_and(|predicate| {
        !matches_production(predicate.clone(), true, 64) && matches_production(predicate, false, 64)
    })
}

pub(super) fn test_scope(file: &str, node: &SyntaxNode) -> bool {
    let relative = file.split_once("/src/").map_or(file, |(_, path)| path);

    file.starts_with("tests/")
        || file.contains("/tests/")
        || file.ends_with("/tests.rs")
        || matches!(relative, "fixtures.rs" | "src/fixtures.rs")
        || relative.starts_with("fixtures/")
        || relative.starts_with("src/fixtures/")
        || node.ancestors().any(|parent| {
            parent.children().filter_map(ast::Attr::cast).any(|attr| test_guard(&attr))
        })
}

fn transparent(path: &str) -> bool {
    matches!(
        path,
        "Arc"
            | "Box"
            | "Rc"
            | "Cell"
            | "RefCell"
            | "Mutex"
            | "RwLock"
            | "std::sync::Arc"
            | "alloc::sync::Arc"
            | "std::boxed::Box"
            | "alloc::boxed::Box"
            | "std::rc::Rc"
            | "alloc::rc::Rc"
            | "std::cell::Cell"
            | "core::cell::Cell"
            | "std::cell::RefCell"
            | "core::cell::RefCell"
            | "std::sync::Mutex"
            | "std::sync::RwLock"
            | "parking_lot::Mutex"
            | "parking_lot::RwLock"
    )
}
