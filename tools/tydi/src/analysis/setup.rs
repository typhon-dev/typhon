//! Compare selected tests within a module tree and recognize simple, accessible fixture wrappers.

use std::{collections, ops};

use ra_ap_syntax::AstNode;
use ra_ap_syntax::ast::{self, HasArgList, HasAttrs, HasName, HasVisibility};

use super::declarations::{compact, conditional};
use super::patterns::tokens;
use crate::config::Config;
use crate::report::Source;
use crate::rules::{self, PARAMETERIZED_SETUP, PREFER_INJECTION, REPEATED_SETUP};

struct Binding {
    call: Option<Call>,
    exact: Vec<String>,
    shape: Vec<String>,
    span: ops::Range<usize>,
}

struct Call {
    args: Vec<String>,
    independent: bool,
    path: String,
}

impl Call {
    fn parse(expr: &ast::Expr) -> Option<Self> {
        let ast::Expr::CallExpr(call) = expr else { return None };
        let ast::Expr::PathExpr(target) = call.expr()? else { return None };
        let path = compact(target.syntax());
        let list = call.arg_list()?;
        let independent = list.args().all(|arg| match arg {
            ast::Expr::Literal(_) => true,
            ast::Expr::PathExpr(path) => compact(path.syntax())
                .chars()
                .all(|ch| ch.is_ascii_uppercase() || ch == '_' || ch.is_ascii_digit()),
            _ => false,
        });
        let args = list.args().map(|arg| compact(arg.syntax())).collect();

        Some(Self { args, independent, path })
    }

    fn shadowed(&self, statements: &ast::StmtList) -> bool {
        let head = self.path.split("::").next().unwrap_or_default();

        statements.syntax().children().any(|item| {
            ast::Use::can_cast(item.kind())
                || item.children().find_map(ast::Name::cast).is_some_and(|name| name.text() == head)
        })
    }
}

struct Candidate {
    bindings: Vec<Binding>,
    owner: String,
    test: bool,
}

#[derive(Default)]
pub(super) struct Index<'input> {
    children: collections::BTreeMap<(&'input str, &'input str), &'input str>,
    parents: collections::BTreeMap<&'input str, Option<&'input str>>,
    scopes: collections::BTreeMap<&'input str, &'input Scope>,
}

impl<'input> Index<'input> {
    pub(super) fn add(&mut self, file: &'input str, scope: &'input Scope) {
        self.scopes.insert(file, scope);
    }

    pub(super) fn child(&mut self, file: &'input str, name: &'input str, child: &'input str) {
        self.children.insert((file, name), child);
        self.parents.entry(child).and_modify(|parent| *parent = None).or_insert(Some(file));
    }

    // Only join across files when an explicit import points to the same owner. Bare
    // names in two unrelated modules do not establish a common constructor.
    fn identity(&self, file: &str, path: &str) -> Option<String> {
        let (head, rest) = path.split_once("::").unwrap_or((path, ""));
        let scope = self.scopes.get(file)?;
        let imported = scope.aliases.get(head);
        let name = imported.map_or(head, String::as_str);
        let (owner, member) = self.resolve(file, name)?;

        Some(format!("{owner}:{member}::{rest}"))
    }

    fn injection(&self, file: &str, candidate: &Candidate, call: &Call) -> Option<String> {
        let scope = self.scopes.get(file)?;

        if !call.independent || !call.path.ends_with("::new") {
            return None;
        }

        let target = self.identity(file, &call.path)?;
        let mut found = None;

        for name in scope.wrappers.keys().chain(scope.aliases.keys()) {
            let path = scope.aliases.get(name).unwrap_or(name);
            let Some((origin, provider)) = self.resolve(file, path) else { continue };
            let Some(wrapper) = self.scopes.get(origin).and_then(|s| s.wrappers.get(provider))
            else {
                continue;
            };

            if (origin != file && !wrapper.visible)
                || (origin == file && provider == candidate.owner)
                || !wrapper.accepts(call)
                || self.identity(origin, &wrapper.call.path).as_ref() != Some(&target)
            {
                continue;
            }

            if found.is_some() {
                return None;
            }

            found = Some(name.clone());
        }

        found
    }

    fn resolve<'path>(
        &self,
        file: &'path str,
        path: &'path str,
    ) -> Option<(&'path str, &'path str)>
    where
        'input: 'path,
    {
        let mut owner = file;
        let mut path = path;

        while let Some((part, tail)) = path.split_once("::") {
            owner = match part {
                "self" => owner,
                "super" => self.parents.get(owner).copied().flatten()?,
                "crate" => self.root(owner)?,
                _ => self.children.get(&(owner, part))?,
            };
            path = tail;
        }

        Some((owner, path))
    }

    pub(super) fn review(&self, config: &Config, selected: impl Fn(&str) -> bool) -> Review {
        let mut review = Review::default();
        let mut groups = collections::BTreeMap::<_, Vec<_>>::new();
        let candidates =
            self.scopes.iter().filter(|(file, _)| selected(file)).flat_map(|(&file, scope)| {
                scope.candidates.iter().map(move |candidate| (file, candidate))
            });

        for (file, candidate) in candidates {
            let Some(first) = candidate.bindings.first() else { continue };
            let owner = first
                .call
                .as_ref()
                .and_then(|call| self.identity(file, &call.path))
                .unwrap_or_else(|| file.to_owned());
            let root = self.root(file).unwrap_or(file);
            let prefix = self.setup_prefix(file, candidate, config, &mut review);
            let variants = [REPEATED_SETUP, PARAMETERIZED_SETUP]
                .into_iter()
                .filter(|id| config.get(id).enabled)
                .flat_map(|id| {
                    prefix
                        .iter()
                        .enumerate()
                        .map(move |(i, step)| (id, &prefix[..=i], step.span.end))
                });

            for (id, steps, end) in variants {
                let occurrence = Occurrence { file, prefix: steps, span: first.span.start..end };
                let signature = occurrence.signature(id);

                groups.entry((id, root, owner.clone(), signature)).or_default().push(occurrence);
            }
        }

        // Only the longest prefix for an identical set of tests is useful. A strict
        // subset can still have an additional shared step worth reporting.
        let mut matches = collections::BTreeMap::new();

        for ((id, _, _, _), group) in groups {
            if group.len() < config.get(id).minimum().unwrap_or(3)
                || (id == PARAMETERIZED_SETUP
                    && group.iter().all(|item| item.same_inputs(&group[0])))
            {
                continue;
            }

            let members = group.iter().map(|item| (item.file, item.span.start)).collect::<Vec<_>>();
            let best = matches.entry(members).or_insert((0, id));

            *best = (*best).max((group[0].span.end, id));
        }

        for (members, (end, id)) in matches {
            let (file, start) = members[0];

            review.push(
                file,
                start..end,
                id,
                format!("{} ({} tests)", rules::message(id), members.len()),
            );
        }

        review
    }

    fn root<'path>(&self, mut file: &'path str) -> Option<&'path str>
    where 'input: 'path {
        for _ in 0..=self.parents.len() {
            let Some(parent) = self.parents.get(file) else { return Some(file) };

            file = (*parent)?;
        }

        None
    }

    fn setup_prefix<'test>(
        &self,
        file: &str,
        candidate: &'test Candidate,
        config: &Config,
        review: &mut Review,
    ) -> &'test [Binding] {
        let mut prefix = candidate.bindings.as_slice();

        if !config.get(PREFER_INJECTION).enabled {
            return if candidate.test { prefix } else { &[] };
        }

        for (at, binding) in candidate.bindings.iter().enumerate() {
            let Some(call) = &binding.call else { continue };
            let Some(name) = self.injection(file, candidate, call) else { continue };
            let message = format!(
                "Consider injecting the `{name}` fixture instead of constructing this input."
            );

            review.push(file, binding.span.clone(), PREFER_INJECTION, message);
            prefix = &candidate.bindings[..at];

            break;
        }

        if candidate.test { prefix } else { &[] }
    }
}

struct Note {
    id: &'static str,
    message: String,
    span: ops::Range<usize>,
}

struct Occurrence<'input> {
    file: &'input str,
    prefix: &'input [Binding],
    span: ops::Range<usize>,
}

impl<'input> Occurrence<'input> {
    fn same_inputs(&self, other: &Self) -> bool {
        self.prefix.iter().zip(other.prefix).all(|(left, right)| left.exact == right.exact)
    }

    fn signature(&self, id: &str) -> Vec<&'input [String]> {
        self.prefix
            .iter()
            .map(|binding| match id {
                REPEATED_SETUP => binding.exact.as_slice(),
                _ => binding.shape.as_slice(),
            })
            .collect()
    }
}

#[derive(Default)]
pub(super) struct Review(collections::BTreeMap<String, Vec<Note>>);

impl Review {
    pub(super) fn emit(&mut self, source: &mut Source<'_>) {
        for note in self.0.remove(source.path).unwrap_or_default() {
            source.emit(note.id, note.span, note.message);
        }
    }

    fn push(&mut self, file: &str, span: ops::Range<usize>, id: &'static str, message: String) {
        self.0.entry(file.to_owned()).or_default().push(Note { id, message, span });
    }
}

#[derive(Default)]
pub(super) struct Scope {
    aliases: collections::BTreeMap<String, String>,
    candidates: Vec<Candidate>,
    wrappers: collections::BTreeMap<String, Wrapper>,
}

impl Scope {
    pub(super) fn record(&mut self, function: &ast::Fn, offset: usize, test: bool, provider: bool) {
        let Some(name) = function.name() else { return };
        let owner = name.text().to_owned();
        let Some(statements) = function.body().and_then(|body| body.stmt_list()) else { return };

        if provider
            && !conditional(function.syntax())
            && statements.statements().next().is_none()
            && let Some(wrapper) = Wrapper::parse(function, &statements)
        {
            self.wrappers.insert(owner, wrapper);

            return;
        }

        let mut bindings = vec![];
        let parameters = function
            .param_list()
            .into_iter()
            .flat_map(|params| params.params())
            .filter_map(|param| param.pat())
            .filter_map(|pat| ast::IdentPat::cast(pat.syntax().clone()))
            .filter_map(|pat| pat.name())
            .map(|name| name.text().to_owned())
            .collect::<Vec<_>>();

        for statement in statements.statements().take(2) {
            let ast::Stmt::LetStmt(binding) = statement else { break };
            let Some(value) = binding.initializer() else { break };

            if !setup_call(&value, &parameters) {
                break;
            }

            let range = binding.syntax().text_range();
            let span = offset + usize::from(range.start())..offset + usize::from(range.end());
            let exact = tokens(binding.syntax(), false);
            let shape = tokens(binding.syntax(), true);
            let call = Call::parse(&value).filter(|call| !call.shadowed(&statements));

            bindings.push(Binding { call, exact, shape, span });
        }

        if !bindings.is_empty() {
            self.candidates.push(Candidate { bindings, owner, test });
        }
    }

    pub(super) fn resolve_names(
        &mut self,
        aliases: &collections::BTreeMap<String, String>,
        definitions: &collections::BTreeMap<String, bool>,
    ) {
        self.wrappers.retain(|name, _| definitions.get(name) == Some(&true));

        if !self.candidates.is_empty() || !self.wrappers.is_empty() {
            self.aliases.clone_from(aliases);
        }
    }
}

struct Wrapper {
    call: Call,
    forwarded: bool,
    visible: bool,
}

impl Wrapper {
    fn parse(function: &ast::Fn, statements: &ast::StmtList) -> Option<Self> {
        let call = Call::parse(&statements.tail_expr()?)?;
        let result = compact(function.ret_type()?.ty()?.syntax());
        let params = function
            .param_list()?
            .params()
            .map(|param| {
                let ast::Pat::IdentPat(pat) = param.pat()? else { return None };

                Some(pat.name()?.text().to_owned())
            })
            .collect::<Option<Vec<_>>>()?;
        let forwarded = !params.is_empty();

        if call.path.strip_suffix("::new") != Some(result.as_str())
            || (forwarded && params != call.args)
            || function.async_token().is_some()
            || function.attrs().any(|attr| attr.simple_name().as_deref() == Some("once"))
        {
            return None;
        }

        Some(Self { call, forwarded, visible: function.visibility().is_some() })
    }

    fn accepts(&self, call: &Call) -> bool {
        if !self.forwarded {
            return self.call.args == call.args;
        }

        self.call.args.len() == call.args.len()
    }
}

pub(super) fn enabled(config: &Config) -> bool {
    [PREFER_INJECTION, REPEATED_SETUP, PARAMETERIZED_SETUP].iter().any(|id| config.get(id).enabled)
}

// Test inputs are already supplied. Invoking them, including through a method
// chain, or asserting a call failed is part of the scenario, not shared setup.
fn setup_call(value: &ast::Expr, parameters: &[String]) -> bool {
    let mut found = false;

    for node in value.syntax().descendants() {
        let target = if let Some(method) = ast::MethodCallExpr::cast(node.clone()) {
            if method
                .name_ref()
                .is_some_and(|name| matches!(name.text(), "expect_err" | "unwrap_err"))
            {
                return false;
            }

            method.receiver()
        } else if let Some(call) = ast::CallExpr::cast(node) {
            call.expr()
        } else {
            continue;
        };

        if let Some(ast::Expr::PathExpr(path)) = target
            && parameters.contains(&compact(path.syntax()))
        {
            return false;
        }

        found = true;
    }

    found
}
