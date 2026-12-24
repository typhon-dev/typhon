//! Resolve the single workspace policy against the statically compiled rule catalog.

use std::{collections, fs, io, ops, path};

use serde::{Deserialize, Serialize};
use toml::Spanned;

use crate::rules::{self, Domain, RULES, Rule};
use crate::workspace;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Severity {
    Error,
    Warning,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Category {
    rules: collections::BTreeMap<Spanned<String>, Override>,
}

/// Validated effective policy. Rule selection only narrows this set.
#[derive(Debug)]
pub struct Config(collections::BTreeMap<&'static str, Policy>);

impl Config {
    /// Resolve the root policy, using built-in conventions if absent.
    ///
    /// # Errors
    /// Returns a diagnostic for unreadable, unknown or inconsistent settings.
    pub fn load(root: &path::Path) -> Result<Self, String> {
        let text = match fs::read_to_string(root.join("tydi.toml")) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
            Err(error) => return Err(format!("tydi.toml: {error}")),
        };

        Self::parse(&text).map_err(|error| format!("tydi.toml: {error}"))
    }

    fn parse(input: &str) -> Result<Self, String> {
        let categories: collections::BTreeMap<Spanned<String>, Category> =
            toml::from_str(input).map_err(|e| e.to_string())?;

        let mut policies: collections::BTreeMap<_, _> =
            RULES.iter().map(|r| (r.id, default_policy(r))).collect();

        for (category, group) in &categories {
            let prefix = category.get_ref();

            if !RULES.iter().any(|r| parts(r.id).0 == prefix) {
                return Err(format!("unknown category {prefix} at bytes {:?}", category.span()));
            }

            for (name, changes) in &group.rules {
                let id = format!("{prefix}.{}", name.get_ref());

                let policy = policies
                    .get_mut(id.as_str())
                    .ok_or_else(|| format!("unknown rule {id} at bytes {:?}", name.span()))?;

                apply(policy, &id, changes)?;
            }
        }

        if let Some(group) = categories.get("file_lines")
            && policies[rules::COHESION].minimum() >= policies[rules::EXCESSIVE].minimum()
        {
            let [lower, upper] = [rules::COHESION, rules::EXCESSIVE].map(|id| {
                let (_, name) = parts(id);

                let location = group
                    .rules
                    .get(name)
                    .and_then(|rule| rule.settings.as_ref()?.minimum.as_ref())
                    .map_or_else(
                        || " (default)".to_owned(),
                        |settings| format!(" at bytes {:?}", settings.span()),
                    );

                format!("file_lines.rules.{name}.settings.minimum{location}")
            });

            return Err(format!("{lower} must be below {upper}"));
        }

        Ok(Self(policies))
    }

    pub(crate) fn enabled(&self, prefix: &str) -> bool {
        self.0.iter().any(|(id, policy)| policy.enabled && id.starts_with(prefix))
    }

    /// Explain an enabled or disabled rule and its effective settings.
    ///
    /// # Errors
    /// Fails if the ID is not registered.
    pub fn explain(&self, id: &str) -> Result<String, String> {
        let rule = lookup(id)?;

        // A custom threshold may be invalid without its companion override.
        let mut selected = Self(collections::BTreeMap::from([(rule.id, self.0[id].clone())]));

        if matches!(id, rules::COHESION | rules::EXCESSIVE) {
            for threshold in [rules::COHESION, rules::EXCESSIVE] {
                selected.0.insert(threshold, self.0[threshold].clone());
            }
        }

        let settings = selected.show()?;
        let owner = rule.owner.map_or("tydi lint and tydi fmt --check", Domain::command);

        Ok(format!(
            "{id}: {}\nCommand: {owner}\nDefault severity: {:?}\n\n\
             Why: {}\nScope: {}\nManual review only; automatic corrections are unavailable.\n\n\
             Example:\n{}\n\nEffective configuration:\n\n{settings}",
            rule.message,
            default_policy(rule).severity,
            rule.rationale,
            rule.scope,
            rule.example,
        ))
    }

    pub(crate) fn get(&self, id: &str) -> &Policy {
        &self.0[id]
    }

    pub(crate) fn packages(&self, id: &str) -> &[String] {
        self.get(id).settings.as_ref().and_then(|s| s.packages.as_deref()).unwrap_or_default()
    }

    pub(crate) fn select(&mut self, ids: &[String], domain: Domain) -> Result<(), String> {
        for id in ids {
            let rule = lookup(id)?;

            if let Some(owner) = rule.owner
                && owner != domain
            {
                return Err(format!("{id} belongs to `{}`", owner.command()));
            }

            if !self.0[id.as_str()].enabled {
                return Err(format!("{id} is disabled"));
            }
        }

        for rule in RULES {
            if let Some(owner) = rule.owner
                && (owner != domain || (!ids.is_empty() && !ids.iter().any(|s| s == rule.id)))
            {
                self.0.get_mut(rule.id).unwrap().enabled = false;
            }
        }

        Ok(())
    }

    /// Emit a complete, reloadable configuration in stable key order.
    ///
    /// # Errors
    /// Returns a TOML serialization error if a rule cannot be represented.
    pub fn show(&self) -> Result<String, String> {
        let mut groups = collections::BTreeMap::new();

        for (id, policy) in &self.0 {
            let (group, name) = parts(id);

            groups
                .entry(group)
                .or_insert_with(collections::BTreeMap::new)
                .entry("rules")
                .or_insert_with(collections::BTreeMap::new)
                .insert(name, policy);
        }

        toml::to_string(&groups).map_err(|e| e.to_string())
    }

    pub(crate) fn validate_members(
        &self,
        project: &cargo_metadata::Metadata,
    ) -> Result<(), String> {
        let members = project.workspace_packages();

        let check = |name: &str| {
            if members.iter().any(|m| m.name.as_str() == name) {
                Ok(())
            } else {
                Err(format!("tydi.toml: unknown workspace package {name}"))
            }
        };

        for tool in self.packages("dependencies.tool_dependency") {
            check(tool)?;
        }

        if let Some(edges) =
            self.get("dependencies.direction").settings.as_ref().and_then(|s| s.forbidden.as_ref())
        {
            for edge in edges {
                check(&edge[0])?;
                check(&edge[1])?;
            }
        }

        if let Some(chains) =
            self.get("features.forwarding").settings.as_ref().and_then(|s| s.chains.as_ref())
        {
            for (name, _) in chains.iter().flatten().filter_map(|step| step.split_once('/')) {
                check(name)?;
            }
        }

        Ok(())
    }

    /// Verify configured member identities without inspecting any Rust source.
    ///
    /// # Errors
    /// Returns an error for an unknown member or unavailable workspace metadata.
    pub fn validate_workspace(&self, root: &path::Path) -> Result<(), String> {
        let project = workspace::metadata(root)?;

        self.validate_members(&project)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Override {
    enabled: Option<Spanned<bool>>,
    fix: Option<Spanned<bool>>,
    settings: Option<Overrides>,
    severity: Option<Spanned<Severity>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Overrides {
    alphabetical: Option<Spanned<bool>>,
    case_sensitive: Option<Spanned<bool>>,
    chains: Option<Spanned<Vec<Vec<String>>>>,
    forbidden: Option<Spanned<Vec<[String; 2]>>>,
    minimum: Option<Spanned<usize>>,
    packages: Option<Spanned<Vec<String>>>,
    paths: Option<Spanned<Vec<String>>>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct Policy {
    pub(crate) enabled: bool,
    fix: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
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
    pub(crate) chains: Option<Vec<Vec<String>>>,
    pub(crate) forbidden: Option<Vec<[String; 2]>>,
    pub(crate) minimum: Option<usize>,
    pub(crate) packages: Option<Vec<String>>,
    pub(crate) paths: Option<Vec<String>>,
}

fn apply(policy: &mut Policy, id: &str, changes: &Override) -> Result<(), String> {
    let (category, name) = parts(id);

    let invalid = |field: &str, span: ops::Range<usize>, reason: &str| {
        format!("{category}.rules.{name}.{field} at bytes {span:?}: {reason}")
    };

    if let Some(settings) = &changes.settings {
        project_settings(id, settings, policy)?;
    }

    if let Some(enabled) = &changes.enabled {
        if requires_data(id) && *enabled.get_ref() && policy.settings.is_none() {
            return Err(invalid("enabled", enabled.span(), "project settings required"));
        }

        if id == rules::PARSE && !enabled.get_ref() {
            return Err(invalid("enabled", enabled.span(), "source.parse is mandatory"));
        }

        policy.enabled = *enabled.get_ref();
    }

    if let Some(severity) = &changes.severity {
        if id == rules::PARSE && *severity.get_ref() != Severity::Error {
            return Err(invalid("severity", severity.span(), "source.parse must be an error"));
        }

        policy.severity = *severity.get_ref();
    }

    if let Some(fix) = &changes.fix
        && *fix.get_ref()
    {
        return Err(invalid("fix", fix.span(), "no safe correction"));
    }

    if let Some(settings) = &changes.settings {
        if let Some(value) = &settings.minimum {
            let minimum = *value.get_ref();

            if policy.minimum().is_none() || minimum == 0 {
                return Err(invalid(
                    "settings.minimum",
                    value.span(),
                    "expected a positive line threshold on a file_lines rule",
                ));
            }

            policy.settings = Some(Settings { minimum: Some(minimum), ..Settings::default() });
        }

        for (name, value) in [
            ("settings.alphabetical", &settings.alphabetical),
            ("settings.case_sensitive", &settings.case_sensitive),
        ] {
            let Some(value) = value else { continue };

            let Some(options) = policy.settings.as_mut().filter(|s| s.alphabetical.is_some())
            else {
                return Err(invalid(name, value.span(), "unsupported setting"));
            };

            if name == "settings.alphabetical" {
                options.alphabetical = Some(*value.get_ref());
            } else {
                options.case_sensitive = Some(*value.get_ref());
            }
        }
    }

    Ok(())
}

fn default_policy(rule: &Rule) -> Policy {
    Policy {
        enabled: !requires_data(rule.id),
        fix: false,
        settings: match rule.id {
            "declarations.group_ordering"
            | "implementations.ordering"
            | "method_ordering.constructors"
            | "method_ordering.instance_methods"
            | "method_ordering.associated_functions" => Some(Settings {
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
                | "fixtures.terminology"
                | "tests.parameterized_cases"
                | "tests.repeated_setup"
        ) {
            Severity::Warning
        } else {
            Severity::Error
        },
    }
}

fn lookup(id: &str) -> Result<&'static Rule, String> {
    RULES.iter().find(|r| r.id == id).ok_or_else(|| format!("unknown rule {id}"))
}

fn parts(id: &str) -> (&str, &str) {
    id.split_once('.').expect("registered rule IDs contain a category")
}

fn project_settings(id: &str, raw: &Overrides, policy: &mut Policy) -> Result<(), String> {
    let mut settings = Settings::default();

    if let Some(paths) = &raw.paths {
        if id != "imports.qualified_macros"
            || paths.get_ref().is_empty()
            || paths
                .get_ref()
                .iter()
                .any(|item| !item.contains("::") || item.split("::").any(str::is_empty))
        {
            return Err(format!(
                "{id}.settings.paths at bytes {:?}: expected qualified macro paths",
                paths.span()
            ));
        }

        settings.paths = Some(paths.get_ref().clone());
    }

    if let Some(packages) = &raw.packages {
        if !matches!(
            id,
            "dependencies.tool_dependency"
                | "dependencies.binary_only"
                | "features.optional_dependency_gate"
        ) || packages.get_ref().is_empty()
            || packages.get_ref().iter().any(String::is_empty)
        {
            return Err(format!("invalid {id}.settings.packages at bytes {:?}", packages.span()));
        }

        settings.packages = Some(packages.get_ref().clone());
    }

    if let Some(edges) = &raw.forbidden {
        if id != "dependencies.direction" || edges.get_ref().is_empty() {
            return Err(format!("invalid {id}.settings.forbidden at bytes {:?}", edges.span()));
        }

        settings.forbidden = Some(edges.get_ref().clone());
    }

    if let Some(chains) = &raw.chains {
        if id != "features.forwarding"
            || chains.get_ref().is_empty()
            || chains.get_ref().iter().any(|chain| {
                chain.len() < 2
                    || chain.iter().any(|step| {
                        step.split('/').count() != 2 || step.split('/').any(str::is_empty)
                    })
            })
        {
            return Err(format!("invalid {id}.settings.chains at bytes {:?}", chains.span()));
        }

        settings.chains = Some(chains.get_ref().clone());
    }

    if requires_data(id) {
        if settings.paths.is_none()
            && settings.packages.is_none()
            && settings.chains.is_none()
            && settings.forbidden.is_none()
        {
            return Err(format!("{id}: incomplete project settings"));
        }

        policy.enabled = true;
        policy.settings = Some(settings);
    }

    Ok(())
}

fn requires_data(id: &str) -> bool {
    matches!(
        id,
        "imports.qualified_macros"
            | "dependencies.tool_dependency"
            | "dependencies.binary_only"
            | "dependencies.direction"
            | "features.optional_dependency_gate"
            | "features.forwarding"
    )
}
