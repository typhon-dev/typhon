//! Resolve the single workspace policy against the statically compiled rule catalog.

use std::{collections, fs, io, ops, path};

use serde::{Deserialize, Serialize};
use toml::Spanned;

use crate::policy::{Policy, Settings, Severity, default_policy, requires_data};
use crate::rules::{self, Domain, RULES, Rule};
use crate::workspace;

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
        let input: FileConfig = toml::from_str(input).map_err(|e| e.to_string())?;
        let mut config = Self(RULES.iter().map(|r| (r.id, default_policy(r))).collect());

        configure(&mut config, Domain::Format, &input.fmt)?;
        configure(&mut config, Domain::Lint, &input.lint)?;

        if let Some(group) = input.lint.get("file_lines")
            && config.get(rules::COHESION).minimum() >= config.get(rules::EXCESSIVE).minimum()
        {
            let [lower, upper] = [rules::COHESION, rules::EXCESSIVE].map(|id| {
                let (_, name) = parts(id);
                let location = group
                    .get(name)
                    .and_then(|rule| rule.settings.as_ref()?.minimum.as_ref())
                    .map_or_else(
                        || " (default)".to_owned(),
                        |settings| format!(" at bytes {:?}", settings.span()),
                    );

                format!("lint.file_lines.{name}.settings.minimum{location}")
            });

            return Err(format!("{lower} must be below {upper}"));
        }

        Ok(config)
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

        let settings = if rule.owner.is_none() {
            "Parsing is mandatory and cannot be configured.".to_owned()
        } else {
            let defaults = Self(collections::BTreeMap::from([(rule.id, default_policy(rule))]));

            format!(
                "Defaults:\n\n{}\nEffective configuration:\n\n{}",
                defaults.show()?,
                selected.show()?
            )
        };
        let owner = rule.owner.map_or("tydi lint and tydi fmt --check", Domain::command);
        let correction = if rule.correctable() {
            "tydi fmt can adjust validated line breaks when fix is enabled."
        } else {
            "Manual review only; automatic corrections are unavailable."
        };

        Ok(format!(
            "{id}: {}\nCommand: {owner}\nDefault severity: {:?}\n\n\
             Why: {}\nScope: {}\n{correction}\n\n\
             Example:\n{}\n\n{settings}",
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

    pub(crate) fn shared_leaves(&self) -> &[String] {
        self.get("dependencies.tool_boundary_violation")
            .settings
            .as_ref()
            .and_then(|settings| settings.shared_leaves.as_deref())
            .unwrap_or_default()
    }

    /// Emit a complete, reloadable configuration in stable key order.
    ///
    /// # Errors
    /// Returns a TOML serialization error if a rule cannot be represented.
    pub fn show(&self) -> Result<String, String> {
        let mut groups = collections::BTreeMap::new();

        for rule in RULES {
            let (Some(domain), Some(policy)) = (rule.owner, self.0.get(rule.id)) else {
                continue;
            };
            let (category, name) = parts(rule.id);
            let fields = RuleFields {
                enabled: policy.enabled,
                fix: (domain == Domain::Format).then_some(policy.fix),
                severity: (domain == Domain::Lint).then_some(policy.severity),
                settings: policy.settings.as_ref(),
            };

            groups
                .entry(domain.namespace())
                .or_insert_with(collections::BTreeMap::new)
                .entry(category)
                .or_insert_with(collections::BTreeMap::new)
                .insert(name, fields);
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

        for tool in
            self.packages("dependencies.tool_boundary_violation").iter().chain(self.shared_leaves())
        {
            check(tool)?;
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

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct FileConfig {
    fmt: Categories,
    lint: Categories,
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
    forbidden: Option<Spanned<Vec<String>>>,
    minimum: Option<Spanned<usize>>,
    packages: Option<Spanned<Vec<String>>>,
    shared_leaves: Option<Spanned<Vec<String>>>,
}

#[derive(Debug, Serialize)]
struct RuleFields<'policy> {
    enabled: bool,
    fix: Option<bool>,
    settings: Option<&'policy Settings>,
    severity: Option<Severity>,
}

type Categories =
    collections::BTreeMap<Spanned<String>, collections::BTreeMap<Spanned<String>, Override>>;

fn apply(
    policy: &mut Policy,
    domain: Domain,
    rule: &Rule,
    changes: &Override,
) -> Result<(), String> {
    let id = rule.id;
    let command = domain.namespace();
    let invalid = |field: &str, span: ops::Range<usize>, reason: &str| {
        format!("{command}.{id}.{field} at bytes {span:?}: {reason}")
    };

    if let Some(settings) = &changes.settings {
        project_settings(id, settings, policy)?;
    }

    if let Some(enabled) = &changes.enabled {
        if requires_data(id) && *enabled.get_ref() && policy.settings.is_none() {
            return Err(invalid("enabled", enabled.span(), "project settings required"));
        }

        policy.enabled = *enabled.get_ref();
    }

    if let Some(severity) = &changes.severity {
        if domain == Domain::Format {
            return Err(invalid("severity", severity.span(), "formatting violations always block"));
        }

        policy.severity = *severity.get_ref();
    }

    if let Some(fix) = &changes.fix {
        if domain == Domain::Lint {
            return Err(invalid("fix", fix.span(), "lint rules are read-only"));
        }

        if *fix.get_ref() && !rule.correctable() {
            return Err(invalid("fix", fix.span(), "no safe correction"));
        }

        policy.fix = *fix.get_ref();
    }

    if let Some(settings) = &changes.settings {
        if let Some(value) = &settings.forbidden {
            if id != rules::EXPLICIT_FEATURES
                || !value.get_ref().iter().all(|pair| valid_pair(pair))
            {
                return Err(invalid(
                    "settings.forbidden",
                    value.span(),
                    "expected package/feature entries for dependencies.forbidden_feature",
                ));
            }

            policy.settings =
                Some(Settings { forbidden: Some(value.get_ref().clone()), ..Settings::default() });
        }

        if let Some(value) = &settings.minimum {
            let minimum = *value.get_ref();

            if matches!(id, rules::PARAMETERIZED_SETUP | rules::REPEATED_SETUP) && minimum < 2 {
                return Err(invalid(
                    "settings.minimum",
                    value.span(),
                    "expected at least two tests",
                ));
            }

            if policy.minimum().is_none() || minimum == 0 {
                return Err(invalid(
                    "settings.minimum",
                    value.span(),
                    "expected a positive threshold on a rule that supports settings.minimum",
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

fn configure(config: &mut Config, domain: Domain, categories: &Categories) -> Result<(), String> {
    let command = domain.namespace();

    for (category, group) in categories {
        let prefix = category.get_ref();

        if !RULES.iter().any(|r| parts(r.id).0 == prefix) {
            return Err(format!(
                "unknown category {command}.{prefix} at bytes {:?}",
                category.span()
            ));
        }

        for (name, changes) in group {
            let id = format!("{prefix}.{}", name.get_ref());
            let path = format!("{command}.{id} at bytes {:?}", name.span());
            let rule = lookup(&id).map_err(|_| format!("unknown rule {path}"))?;
            let Some(owner) = rule.owner else {
                return Err(format!("{path}: {id} is mandatory and cannot be configured"));
            };

            if owner != domain {
                return Err(format!("{path}: use [{}.{}] instead", owner.namespace(), id));
            }

            apply(config.0.get_mut(rule.id).unwrap(), domain, rule, changes)?;
        }
    }

    Ok(())
}

fn lookup(id: &str) -> Result<&'static Rule, String> {
    RULES.iter().find(|r| r.id == id).ok_or_else(|| format!("unknown rule {id}"))
}

fn parts(id: &str) -> (&str, &str) {
    id.split_once('.').expect("registered rule IDs contain a category")
}

fn project_settings(id: &str, raw: &Overrides, policy: &mut Policy) -> Result<(), String> {
    if let Some(leaves) = &raw.shared_leaves
        && (id != "dependencies.tool_boundary_violation"
            || leaves.get_ref().iter().any(|leaf| {
                leaf.is_empty()
                    || raw.packages.as_ref().is_some_and(|tools| tools.get_ref().contains(leaf))
            }))
    {
        return Err(format!(
            "invalid lint.{id}.settings.shared_leaves at bytes {:?}",
            leaves.span()
        ));
    }

    let Some(packages) = &raw.packages else {
        return if requires_data(id) {
            Err(format!("lint.{id}: incomplete project settings"))
        } else {
            Ok(())
        };
    };

    if !requires_data(id)
        || packages.get_ref().is_empty()
        || packages.get_ref().iter().any(String::is_empty)
    {
        return Err(format!("invalid lint.{id}.settings.packages at bytes {:?}", packages.span()));
    }

    policy.enabled = true;
    policy.settings = Some(Settings {
        packages: Some(packages.get_ref().clone()),
        shared_leaves: raw.shared_leaves.as_ref().map(|leaves| leaves.get_ref().clone()),
        ..Settings::default()
    });

    Ok(())
}

fn valid_pair(pair: &str) -> bool {
    let Some((package, feature)) = pair.split_once('/') else { return false };

    !package.is_empty()
        && !feature.is_empty()
        && package.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
        && feature.chars().all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '+' | '.'))
}
