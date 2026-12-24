//! Resolve the single workspace policy against the statically compiled rule catalog.

use std::{collections, fs, io, path};

use serde::{Deserialize, Serialize};
use toml::Spanned;

use crate::rules::{self, Domain, RULES, Rule};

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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Override {
    enabled: Option<Spanned<bool>>,
    fix: Option<Spanned<bool>>,
    settings: Option<Spanned<Settings>>,
    severity: Option<Spanned<Severity>>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub(crate) struct Policy {
    pub(crate) enabled: bool,
    fix: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) settings: Option<Settings>,
    pub(crate) severity: Severity,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    pub(crate) minimum: usize,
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

    /// Explain an enabled or disabled rule and its effective settings.
    ///
    /// # Errors
    /// Fails if the ID is not registered.
    pub fn explain(&self, id: &str) -> Result<String, String> {
        let rule = lookup(id)?;
        let selected = Self(collections::BTreeMap::from([(rule.id, self.0[id])]));
        let settings = selected.show()?;
        let owner = rule.owner.map_or("tydi lint and tydi fmt --check", Domain::command);

        Ok(format!(
            "{id}: {}\nCommand: {owner}\nManual review only; automatic corrections are unavailable.\nDefault severity: {:?}\n\n{settings}",
            rule.message,
            default_policy(rule).severity
        ))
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

    pub(crate) fn get(&self, id: &str) -> Policy {
        self.0[id]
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

    fn parse(input: &str) -> Result<Self, String> {
        let categories: collections::BTreeMap<Spanned<String>, Category> =
            toml::from_str(input).map_err(|e| e.to_string())?;

        let mut policies: collections::BTreeMap<_, _> =
            RULES.iter().map(|r| (r.id, default_policy(r))).collect();

        for (category, group) in categories {
            let prefix = category.get_ref();

            if !RULES.iter().any(|r| parts(r.id).0 == prefix) {
                return Err(format!("unknown category {prefix} at bytes {:?}", category.span()));
            }

            for (name, changes) in group.rules {
                let id = format!("{prefix}.{}", name.get_ref());

                let policy = policies
                    .get_mut(id.as_str())
                    .ok_or_else(|| format!("unknown rule {id} at bytes {:?}", name.span()))?;

                apply(policy, &id, changes)?;
            }
        }

        if policies[rules::COHESION].settings.unwrap().minimum
            >= policies[rules::EXCESSIVE].settings.unwrap().minimum
        {
            return Err("file_lines.rules.cohesion.settings.minimum must be below excessive.settings.minimum".into());
        }

        Ok(Self(policies))
    }
}

fn apply(policy: &mut Policy, id: &str, changes: Override) -> Result<(), String> {
    if let Some(enabled) = changes.enabled {
        policy.enabled = enabled.into_inner();
    }

    if let Some(severity) = changes.severity {
        policy.severity = severity.into_inner();
    }

    if id == rules::PARSE && (!policy.enabled || policy.severity != Severity::Error) {
        return Err("source.parse is a mandatory error".into());
    }

    if let Some(fix) = changes.fix
        && *fix.get_ref()
    {
        return Err(format!("{id}.fix: no safe correction at bytes {:?}", fix.span()));
    }

    if let Some(settings) = changes.settings {
        if policy.settings.is_none() || settings.get_ref().minimum == 0 {
            return Err(format!("invalid {id}.settings at bytes {:?}", settings.span()));
        }

        policy.settings = Some(settings.into_inner());
    }

    Ok(())
}

fn default_policy(rule: &Rule) -> Policy {
    Policy {
        enabled: true,
        fix: false,
        settings: rule.minimum.map(|minimum| Settings { minimum }),
        severity: if rule.id == rules::COHESION { Severity::Warning } else { Severity::Error },
    }
}

fn lookup(id: &str) -> Result<&'static Rule, String> {
    RULES.iter().find(|r| r.id == id).ok_or_else(|| format!("unknown rule {id}"))
}

fn parts(id: &str) -> (&str, &str) {
    id.split_once('.').expect("registered rule IDs contain a category")
}
