# YAML Conventions

This document outlines YAML conventions for the Typhon project.

Use it for GitHub configuration, Dependabot configuration, YAML lint configuration, and any future
YAML-based project configuration.

## Project Configuration

YAML linting is defined by [`.yamllint`](../../.yamllint). YAML formatting also follows
[`.prettierrc.toml`](../../.prettierrc.toml), including the YAML override that disables bracket
spacing.

Use those configuration files for exact option values and ignore behavior rather than a separate
option inventory in this guide.

## File Structure

- Include a YAML language server schema comment when a schema is available
- Use the YAML document start marker `---` after schema declarations
- Use two-space indentation
- Insert blank lines between top-level keys
- Insert blank lines between list items when list items are objects
- Do not insert blank lines between simple key-value pairs in the same object
- Keep configuration complete and schema-valid

Example:

```yaml
# yaml-language-server: $schema=https://json.schemastore.org/dependabot-2.0.json
---
version: 2

updates:
  - directory: /
    package-ecosystem: cargo
    schedule:
      interval: weekly
```

## Keys and Values

- Outside GitHub Actions workflows, alphabetize keys within each object level when it does not
  conflict with schema semantics
- Omit quotes unless YAML syntax requires them
- Use double quotes when quotes are required
- Use single quotes only when double quotes would require excessive escaping
- Quote strings that YAML might otherwise interpret as booleans, numbers, or dates
- Avoid empty braces for mappings; use explicit empty mappings when a schema requires one

## GitHub Configuration

For files under `.github/`:

- Keep workflow and Dependabot configuration schema-valid
- Use explicit versions for GitHub Actions unless the project intentionally uses floating tags
- Keep continuous integration commands aligned with the direct commands in
  [`CONTRIBUTING.md`](../../CONTRIBUTING.md#development-commands)
- Apply [`shell conventions`](shell.md) to embedded shell snippets

Use logical rather than alphabetical key ordering throughout GitHub Actions workflows. Put workflow
identity (`name`, then optional `run-name`) first, followed by `on`, `permissions`, `env`,
`defaults`, `concurrency`, and `jobs`, omitting unused fields. Within jobs and steps, place identity
and execution conditions before runner/settings details and executable steps or commands. Group
action inputs by purpose rather than sorting their names.

Use lowercase kebab-case job IDs. For the check name, replace hyphens with spaces and capitalize
only acronyms (`pgo` becomes `PGO`). Name the tool or task, not the command line. Omit words already
supplied by the workflow (`Dependencies` uses `policy` and `review`), but keep tool names intact
(`actionlint` in `Lint`).

Job IDs are local to a workflow. If two workflows use the same ID, qualify only the check name to
keep required checks distinct. For example, `Format` and `Lint` both use the job ID `tydi`, with
check names `tydi fmt` and `tydi lint`, respectively.

When renaming a required check, verify the new name on the open PR before replacing the old name in
the branch ruleset. Confirm the new check is required before merging.

Define environment variables at the narrowest useful scope. Keep a tool version in the consuming
job's `env` when only that job uses it; use workflow scope only for values shared across jobs.

Use compact flow-style arrays for short scalar lists, such as `branches: [main]`. Expand longer or
more complex collections when that improves readability. Preserve the meaningful execution order of
steps; key ordering must not change workflow behavior.

Avoid folded scalars (`>` or `>-`) in workflows when short expressions or simple long strings are
clearer. Use literal blocks (`|`) for multi-line `run` scripts. Keep formatters and linters enabled
rather than adding ignore directives to preserve layout.

For future YAML domains such as continuous integration, deployment, Kubernetes, or application
configuration, keep files schema-valid and apply the same repository formatter, linter, quoting, and
placeholder rules.

## Placeholder Policy

Do not leave placeholder YAML configuration. Use complete values or omit incomplete configuration.

If future work must be recorded in YAML, use a dated blocker comment:

```yaml
# TODO(2026-08-15): Add production deployment schedule after release policy is approved.
# Blocked by TY-123. Contact: release maintainers.
```

## Validation

Check changed and newly created YAML files by explicit path:

```shell
yamllint <file>
```

For broad project validation, also check tracked files:

```shell
git ls-files -z -- '*.yml' '*.yaml' '.yamllint' | xargs -0 yamllint
```

The tracked-file scan omits untracked additions. Confirm the linter actually processed each intended
path; `.yamllint` reads ignore rules from `.gitignore`. Keep unrelated local-only files outside the
validation scope.

When formatting is in scope, also run:

```shell
prettier --check <file>
```
