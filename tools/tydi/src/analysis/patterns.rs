//! Compare sibling test signatures and exact setup prefixes without proposing rewrites.

use std::collections;

use ra_ap_syntax::ast::{self, HasLoopBody};
use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode};

use super::declarations::compact;
use crate::report::Source;

const CASES: &str = "tests.parameterized_cases";
const SETUP: &str = "tests.repeated_setup";

#[derive(Default)]
pub(super) struct Patterns {
    bodies: collections::BTreeMap<Vec<String>, Vec<(String, SyntaxNode)>>,
    prefixes: collections::BTreeMap<Vec<String>, Vec<SyntaxNode>>,
}

impl Patterns {
    pub(super) fn check(&self, source: &mut Source<'_>) {
        for group in self.bodies.values() {
            if group.len() >= 3 && group.iter().any(|(body, _)| body != &group[0].0) {
                source.flag(CASES, &group[0].1);
            }
        }

        for (prefix, group) in &self.prefixes {
            if group.len() < 3 {
                continue;
            }

            if prefix.len() == 1
                && self.prefixes.iter().any(|(other, tests)| {
                    other.len() == 2 && other.starts_with(prefix) && group == tests
                })
            {
                continue;
            }

            source.flag(SETUP, &group[0]);
        }
    }

    pub(super) fn record(&mut self, source: &mut Source<'_>, function: &ast::Fn) {
        let Some(body) = function.body() else { return };

        for node in body.syntax().descendants().filter_map(ast::ForExpr::cast) {
            if named_loop(&node) {
                source.flag(CASES, node.syntax());
            }
        }

        if function
            .param_list()
            .is_some_and(|p| p.params().next().is_none() && p.self_param().is_none())
        {
            self.bodies
                .entry(tokens(body.syntax(), true))
                .or_default()
                .push((tokens(body.syntax(), false).join(" "), function.syntax().clone()));
        }

        let Some(statements) = body.stmt_list() else { return };
        let mut prefix = vec![];

        for statement in statements.statements().take(2) {
            let ast::Stmt::LetStmt(binding) = statement else { break };

            if !binding.initializer().is_some_and(|value| has_call(&value)) {
                break;
            }

            prefix.push(tokens(binding.syntax(), false).join(" "));
            self.prefixes.entry(prefix.clone()).or_default().push(function.syntax().clone());
        }
    }
}

fn has_call(value: &ast::Expr) -> bool {
    value
        .syntax()
        .descendants()
        .any(|node| matches!(node.kind(), SyntaxKind::CALL_EXPR | SyntaxKind::METHOD_CALL_EXPR))
}

fn named_loop(node: &ast::ForExpr) -> bool {
    let Some(pat) = node.pat() else { return false };
    let Some(body) = node.loop_body() else { return false };

    pat.syntax().descendants().any(|part| part.kind() == SyntaxKind::IDENT_PAT)
        && body
            .syntax()
            .descendants()
            .filter_map(ast::MacroCall::cast)
            .filter_map(|call| call.path())
            .any(|path| {
                matches!(compact(path.syntax()).as_str(), "assert" | "assert_eq" | "assert_ne")
            })
}

fn tokens(node: &SyntaxNode, normalize: bool) -> Vec<String> {
    node.descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| {
            let kind = token.kind();

            if normalize && kind.is_literal() {
                format!("{kind:?}")
            } else if normalize && matches!(kind, SyntaxKind::TRUE_KW | SyntaxKind::FALSE_KW) {
                "bool".into()
            } else {
                format!("{kind:?}:{}", token.text())
            }
        })
        .collect()
}
