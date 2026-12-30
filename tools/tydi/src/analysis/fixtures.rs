//! Resolve rstest attributes, providers and injected bindings before issuing test diagnostics.

use std::{collections, ops};

use ra_ap_syntax::ast::{self, HasAttrs, HasName};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, TextSize};

use super::declarations::{Role, compact, conditional, test_function};
use super::patterns::Patterns;
use super::{contracts, imports, setup};
use crate::config::Config;
use crate::report::Source;
use crate::rules;

const AMBIGUOUS: &str = "fixtures.ambiguous_call";
const DIRECT: &str = "fixtures.direct_call";

struct Binding {
    name: String,
    scope: TextRange,
    target: Option<String>,
}

impl Binding {
    fn pattern(pat: &ast::IdentPat) -> Option<Self> {
        let name = pat.name()?.text().to_owned();
        let scope = pat
            .syntax()
            .ancestors()
            .find(|n| {
                matches!(
                    n.kind(),
                    SyntaxKind::FN
                        | SyntaxKind::STMT_LIST
                        | SyntaxKind::CLOSURE_EXPR
                        | SyntaxKind::MATCH_ARM
                        | SyntaxKind::FOR_EXPR
                )
            })?
            .text_range();

        if let Some(stmt) = pat.syntax().ancestors().find_map(ast::LetStmt::cast) {
            let start = stmt.syntax().text_range().end();

            if start <= scope.end() {
                let target = match stmt.initializer() {
                    Some(ast::Expr::PathExpr(value)) => Some(compact(value.syntax())),
                    _ => None,
                };

                return Some(Self { name, scope: TextRange::new(start, scope.end()), target });
            }
        }

        Some(Self { name, scope, target: None })
    }

    fn collect(function: &ast::Fn) -> Vec<Self> {
        let mut bindings = vec![];

        for node in function.syntax().descendants().skip(1) {
            if let Some(pat) = ast::IdentPat::cast(node.clone()) {
                bindings.extend(Self::pattern(&pat));
            } else if let Some(scope) =
                node.parent().filter(|parent| parent.kind() == SyntaxKind::STMT_LIST)
            {
                bindings.extend(Self::items(&node, scope.text_range()));
            }
        }

        bindings
    }

    fn items(node: &SyntaxNode, scope: TextRange) -> Vec<Self> {
        if let Some(item) = ast::Use::cast(node.clone()) {
            return imports::leaves(&item)
                .into_iter()
                .map(|import| Self { name: import.alias, scope, target: None })
                .collect();
        }

        node.children()
            .find_map(ast::Name::cast)
            .map(|name| Self { name: name.text().to_owned(), scope, target: None })
            .into_iter()
            .collect()
    }
}

#[derive(Default)]
pub(super) struct Providers {
    aliases: collections::BTreeMap<String, String>,
    calls: Vec<(String, ops::Range<usize>, bool)>,
    definitions: collections::BTreeMap<String, bool>,
    pub(super) setup: setup::Scope,
}

impl Providers {
    pub(super) fn collect(scope: &SyntaxNode, offset: usize, analyze_setup: bool) -> Self {
        let mut facts = Self { aliases: imports::aliases(scope), ..Self::default() };
        let mut seen: collections::BTreeSet<_> = facts.aliases.keys().cloned().collect();

        for function in scope.children().filter_map(ast::Fn::cast) {
            let Some(name) = function.name() else { continue };
            let attrs = attributes(&function, &facts.aliases);
            let provider = attrs.iter().any(|(_, role)| *role == Role::Fixture);
            let unique = seen.insert(name.text().to_owned());
            let test = test_function(&function)
                || attrs.iter().any(|(_, role)| *role == Role::Parameterized);

            if analyze_setup && (test || provider) {
                facts.setup.record(&function, offset, test, provider);
            }

            if !unique {
                facts.aliases.remove(name.text());
            }

            if provider || facts.definitions.contains_key(name.text()) {
                facts
                    .definitions
                    .insert(name.text().to_owned(), unique && !conditional(function.syntax()));
            }
        }

        for function in scope.children().filter_map(ast::Fn::cast) {
            facts.function_calls(&function, offset);
        }

        facts.setup.resolve_names(&facts.aliases, &facts.definitions);

        facts
    }

    pub(super) fn check(
        &self,
        source: &mut Source<'_>,
        mut lookup: impl FnMut(&str) -> Option<bool>,
    ) {
        for (path, span, indirect) in &self.calls {
            let Some(certain) = lookup(path) else { continue };
            let id = if certain && !indirect { DIRECT } else { AMBIGUOUS };

            source.emit(id, span.clone(), rules::message(id).into());
        }
    }

    fn function_calls(&mut self, function: &ast::Fn, offset: usize) {
        let bindings = Binding::collect(function);
        let framework = !attributes(function, &self.aliases).is_empty();
        let mut record = |name: String, range: TextRange| {
            let Some((target, indirect)) = binding_target(&bindings, &name, range.start()) else {
                return;
            };

            if self.definitions.contains_key(target)
                || self.aliases.contains_key(target)
                || target.contains("::")
            {
                self.calls.push((
                    target.to_owned(),
                    offset + usize::from(range.start())..offset + usize::from(range.end()),
                    indirect,
                ));
            }
        };

        for node in function.syntax().descendants() {
            if !matches!(
                node.kind(),
                SyntaxKind::CALL_EXPR | SyntaxKind::TOKEN_TREE_META | SyntaxKind::MACRO_CALL
            ) || node.ancestors().find_map(ast::Fn::cast).as_ref() != Some(function)
            {
                continue;
            }

            if let Some(ast::Expr::PathExpr(expr)) =
                ast::CallExpr::cast(node.clone()).and_then(|call| call.expr())
            {
                record(compact(expr.syntax()), expr.syntax().text_range());
            } else if let Some(tree) = expressions(&node, framework) {
                token_calls(&tree, &mut record);
            }
        }
    }

    pub(super) fn lookup(&self, name: &str) -> Option<bool> {
        self.definitions.get(name).copied()
    }

    pub(super) fn target<'input>(&'input self, name: &'input str) -> &'input str {
        self.aliases.get(name).map_or(name, String::as_str)
    }
}

fn attributes(
    function: &ast::Fn,
    aliases: &collections::BTreeMap<String, String>,
) -> Vec<(ast::Path, Role)> {
    function
        .attrs()
        .flat_map(|attr| attr.syntax().descendants().filter_map(ast::Meta::cast))
        .filter_map(|meta| meta.path())
        .filter_map(|path| {
            let text = compact(path.syntax());
            let role = match aliases.get(&text).unwrap_or(&text).as_str() {
                "rstest::fixture" => Role::Fixture,
                "rstest::rstest" => Role::Parameterized,
                _ => return None,
            };

            Some((path, role))
        })
        .collect()
}

fn binding_target<'input>(
    bindings: &'input [Binding],
    name: &'input str,
    at: TextSize,
) -> Option<(&'input str, bool)> {
    let active = |key: &str| {
        bindings.iter().rev().find(|b| b.scope.contains(at) && (b.name == key || b.name == "*"))
    };

    if let Some(binding) = active(name) {
        let target = binding.target.as_deref()?;

        return active(target).is_none().then_some((target, true));
    }

    Some((name, false))
}

pub(super) fn calls(config: &Config) -> bool {
    config.get(DIRECT).enabled || config.get(AMBIGUOUS).enabled || setup::enabled(config)
}

fn case_descriptions(source: &mut Source<'_>, func: &ast::Fn) {
    for attr in func.attrs() {
        for meta in attr.syntax().descendants().filter_map(ast::Meta::cast) {
            let Some(path) = meta.path() else { continue };

            if compact(path.syntax()) == "case" {
                source.flag("tests.missing_case_description", attr.syntax());
            } else if path.qualifier().is_some_and(|parent| compact(parent.syntax()) == "case")
                && let Some(name) = path.segment().and_then(|segment| segment.name_ref())
                && generic_description(name.text())
            {
                source.flag("tests.generic_case_description", name.syntax());
            }
        }
    }
}

fn data_parameter(param: &ast::Param) -> bool {
    param
        .attrs()
        .filter_map(|attr| attr.path())
        .any(|path| matches!(compact(path.syntax()).as_str(), "case" | "values" | "ignore"))
}

fn expressions(node: &SyntaxNode, framework: bool) -> Option<ast::TokenTree> {
    if let Some(call) = ast::MacroCall::cast(node.clone()) {
        return matches!(
            compact(call.path()?.syntax()).as_str(),
            "assert"
                | "assert_eq"
                | "assert_ne"
                | "debug_assert"
                | "debug_assert_eq"
                | "debug_assert_ne"
        )
        .then(|| call.token_tree())
        .flatten();
    }

    let meta = ast::TokenTreeMeta::cast(node.clone())?;
    let path = compact(meta.path()?.syntax());

    if framework && (path == "case" || path.starts_with("case::") || path == "with") {
        meta.token_tree()
    } else {
        None
    }
}

fn fixture(source: &mut Source<'_>, scope: &SyntaxNode, function: &ast::Fn) {
    let Some(name) = function.name() else { return };
    let unit = source.path.ends_with("/src/fixtures.rs") || source.path.contains("/src/fixtures/");
    let integration = source.path.contains("/tests/fixtures/");
    let inline = scope
        .ancestors()
        .filter_map(ast::Module::cast)
        .any(|module| module.name().is_some_and(|name| name.text() == "fixtures"));
    let routing = scope
        .children()
        .filter_map(ast::Module::cast)
        .any(|module| module.semicolon_token().is_some());

    if routing || !(unit || integration || inline && source.path.contains("/src/")) {
        source.flag("fixtures.misplaced_provider", name.syntax());
    }

    naming(source, &name);
}

fn function_policy(
    source: &mut Source<'_>,
    scope: &SyntaxNode,
    func: &ast::Fn,
    aliases: &collections::BTreeMap<String, String>,
    types: &mut Option<contracts::Scope>,
    contracts: &mut contracts::File,
) {
    let attrs = attributes(func, aliases);
    let test = test_function(func);

    if attrs.is_empty() && !test {
        if scope.kind() != SyntaxKind::ASSOC_ITEM_LIST
            && source.config.get(contracts::HELPER).enabled
        {
            contracts::helper(source, func, contracts);
        }

        return;
    }

    for (path, _) in &attrs {
        if path.qualifier().is_none() {
            source.flag("tests.unqualified_attribute", path.syntax());
        }
    }

    let provider = attrs.iter().any(|(_, role)| *role == Role::Fixture);

    if provider {
        fixture(source, scope, func);

        if contracts::enabled(source.config) {
            types
                .get_or_insert_with(|| contracts::Scope::new(scope))
                .check(source, func, contracts);
        }
    }

    if attrs.iter().any(|(_, role)| *role == Role::Parameterized) {
        case_descriptions(source, func);
    }

    if !attrs.is_empty()
        && let Some(params) = func.param_list()
    {
        for param in params.params() {
            if data_parameter(&param) {
                continue;
            }

            if let Some(ast::Pat::IdentPat(pat)) = param.pat()
                && let Some(name) = pat.name()
            {
                naming(source, &name);
            }
        }
    }

    for binding in func.syntax().descendants().filter_map(ast::IdentPat::cast) {
        if let Some(name) = binding.name()
            && terminology(name.text())
            && binding.syntax().ancestors().find_map(ast::Fn::cast).as_ref() == Some(func)
        {
            source.flag("tests.test_double_binding_name", name.syntax());
        }
    }

    for doc in func.syntax().children().filter_map(ast::DocComment::cast) {
        if terminology(&doc.syntax().text().to_string()) {
            source.flag("tests.test_double_documentation", doc.syntax());
        }
    }

    if let Some(name) = func.name()
        && terminology(name.text())
    {
        let id = if provider {
            "fixtures.test_double_provider_name"
        } else {
            "tests.test_double_function_name"
        };

        source.flag(id, name.syntax());
    }
}

fn generic_description(name: &str) -> bool {
    let stem = name.trim_end_matches(|ch: char| ch.is_ascii_digit());

    matches!(
        stem.strip_suffix('_').unwrap_or(stem),
        "case" | "example" | "fixture" | "invalid" | "ok" | "one" | "success" | "test" | "valid"
    )
}

pub(super) fn lint(source: &mut Source<'_>, root: &SyntaxNode, contracts: &mut contracts::File) {
    let offset = usize::from(source.text.starts_with('\u{feff}')) * 3;

    for scope in root.descendants().filter(|node| {
        matches!(
            node.kind(),
            SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST | SyntaxKind::ASSOC_ITEM_LIST
        )
    }) {
        let mut types = None;
        let mut patterns = Patterns::default();
        let aliases = imports::aliases(&scope);

        for func in scope.children().filter_map(ast::Fn::cast) {
            function_policy(source, &scope, &func, &aliases, &mut types, contracts);

            if source.config.get(contracts::HELPER).enabled {
                nested_helpers(source, &func, &aliases, contracts);
            }

            if test_function(&func) && attributes(&func, &aliases).is_empty() {
                patterns.record(source, &func);
            }
        }

        patterns.check(source);

        if scope != *root && calls(source.config) {
            let providers = Providers::collect(&scope, offset, setup::enabled(source.config));
            let mut index = setup::Index::default();

            providers.check(source, |name| providers.lookup(name));
            index.add(source.path, &providers.setup);
            index.review(source.config, |_| true).emit(source);
        }
    }
}

fn naming(source: &mut Source<'_>, name: &ast::Name) {
    if name.text().to_ascii_lowercase().contains("fixture") {
        source.flag("fixtures.redundant_fixture_term", name.syntax());
    }
}

fn nested_helpers(
    source: &mut Source<'_>,
    function: &ast::Fn,
    aliases: &collections::BTreeMap<String, String>,
    contracts: &mut contracts::File,
) {
    for nested in function.syntax().descendants().filter_map(ast::Fn::cast) {
        if nested.syntax().parent().is_some_and(|node| node.kind() == SyntaxKind::STMT_LIST)
            && !test_function(&nested)
            && attributes(&nested, aliases).is_empty()
        {
            contracts::helper(source, &nested, contracts);
        }
    }
}

fn terminology(text: &str) -> bool {
    let text = text.to_ascii_lowercase();

    text.split(|c: char| !c.is_alphanumeric()).any(|word| matches!(word, "mock" | "fake" | "dummy"))
        || text.contains("test_double")
        || text.contains("test double")
}

fn token_calls(tree: &ast::TokenTree, record: &mut impl FnMut(String, TextRange)) {
    let mut previous = None;
    let mut qualified = false;

    for part in tree.syntax().children_with_tokens().filter(|it| !it.kind().is_trivia()) {
        if part.kind() == SyntaxKind::TOKEN_TREE
            && part
                .as_node()
                .is_some_and(|n| n.first_token().is_some_and(|t| t.kind() == SyntaxKind::L_PAREN))
            && let Some((name, span)) = previous.take()
        {
            record(name, span);
        }

        previous = part
            .as_token()
            .filter(|t| t.kind() == SyntaxKind::IDENT && !qualified)
            .map(|t| (t.text().to_owned(), t.text_range()));
        qualified = matches!(part.kind(), SyntaxKind::DOT | SyntaxKind::COLON | SyntaxKind::COLON2);
    }
}
