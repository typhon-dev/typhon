//! Built-in rule policy and typed settings shared by configuration and analysis.

use serde::{Deserialize, Serialize};

use crate::rules::{self, Rule};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub(crate) struct Policy {
    pub(crate) enabled: bool,
    pub(crate) fix: bool,
    pub(crate) settings: Option<Settings>,
    pub(crate) severity: Severity,
}

impl Policy {
    pub(crate) fn inverted(&self, left: &str, right: &str) -> bool {
        match &self.settings {
            Some(Settings { alphabetical: Some(false), .. }) => false,
            Some(Settings { case_sensitive: Some(true), .. }) => left > right,
            _ => left.to_ascii_lowercase() > right.to_ascii_lowercase(),
        }
    }

    pub(crate) fn minimum(&self) -> Option<usize> {
        self.settings.as_ref()?.minimum
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Settings {
    pub(crate) alphabetical: Option<bool>,
    pub(crate) case_sensitive: Option<bool>,
    pub(crate) forbidden: Option<Vec<String>>,
    pub(crate) minimum: Option<usize>,
    pub(crate) packages: Option<Vec<String>>,
    pub(crate) shared_leaves: Option<Vec<String>>,
}

pub(crate) fn default_policy(rule: &Rule) -> Policy {
    Policy {
        enabled: !requires_data(rule.id),
        fix: rule.correctable(),
        settings: match rule.id {
            rules::EXPLICIT_FEATURES => {
                Some(Settings { forbidden: Some(vec![]), ..Settings::default() })
            }
            "declarations.misordered_group_members"
            | "implementations.misordered_impls"
            | "method_ordering.misordered_constructors"
            | "method_ordering.misordered_instance_methods"
            | "method_ordering.misordered_associated_functions" => Some(Settings {
                alphabetical: Some(true),
                case_sensitive: Some(false),
                ..Settings::default()
            }),
            _ => rule
                .minimum
                .map(|minimum| Settings { minimum: Some(minimum), ..Settings::default() }),
        },
        severity: if matches!(
            rule.id,
            rules::COHESION
                | "fixtures.ambiguous_call"
                | "fixtures.test_double_provider_name"
                | "tests.test_double_binding_name"
                | "tests.test_double_documentation"
                | "tests.test_double_function_name"
                | "tests.unparameterized_cases"
                | rules::PARAMETERIZED_SETUP
                | rules::PREFER_INJECTION
                | rules::REPEATED_SETUP
        ) {
            Severity::Warning
        } else {
            Severity::Error
        },
    }
}

pub(crate) fn requires_data(id: &str) -> bool {
    matches!(
        id,
        "dependencies.tool_boundary_violation" | "dependencies.binary_dependency_in_library"
    )
}
