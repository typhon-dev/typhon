# YAML Conventions

This document outlines YAML conventions for the Typhon project.

Use it for GitHub configuration, Dependabot configuration, YAML lint configuration, and any future
YAML-based project configuration.

## Project Configuration

YAML linting is defined by [`.yamllint`](../../.yamllint). YAML formatting also follows
[`.prettierrc.toml`](../../.prettierrc.toml), including the YAML override that disables bracket
spacing.

Important YAML settings:

| Setting             | Value                                |
| ------------------- | ------------------------------------ |
| Base rules          | `extends: default`                   |
| Indentation         | 2 spaces                             |
| Line length         | Warning at 120 characters            |
| Quote style         | Double quotes when quotes are needed |
| Quotes required     | **ONLY** when syntactically required |
| Braces              | Non-empty inline braces forbidden    |
| Truthy key checking | Disabled for keys                    |
| Ignore source       | `.gitignore`                         |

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

- Alphabetize keys within each object level when it does not conflict with schema semantics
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

For targeted YAML validation, run:

```shell
yamllint <file>
```

For broad project validation, run:

```shell
git ls-files -z -- '*.yml' '*.yaml' '.yamllint' | xargs -0 yamllint
```

When formatting is in scope, also run:

```shell
prettier --check <file>
```
