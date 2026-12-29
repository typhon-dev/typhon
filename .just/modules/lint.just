import "../lib/config.just"

[private]
mod tools "tools.just"

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Run all linters")]
[group("lint")]
_: actions markdown rust shell yaml

[doc("Check GitHub Actions workflows")]
[group("lint")]
[working-directory(root_dir)]
actions: (tools::ensure "actionlint") (tools::ensure "shellcheck")
    {{ info(banner("actionlint", "workflows")) }}

    {{ actionlint }} -shellcheck {{ shellcheck }}

    {{ info(done_msg()) }}

[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("keep-going", long, value="--keep-going", help="Continue checking independent packages after errors")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the Cargo diagnostic format")]
[doc("Run strict Clippy on all Cargo targets and features without linting dependencies")]
[group("lint")]
[working-directory(root_dir)]
clippy locked=false packages=[] message-format="human" keep-going=false:
    {{ info(banner("cargo clippy", cargo_scope_label(packages))) }}

    {{ cargo }} clippy {{ cargo_scope(packages) }} \
      --all-targets --all-features {{ quote([locked, keep-going, message_args(message-format)]) }} --no-deps -- -D warnings

    {{ info(done_msg()) }}

[arg("paths", help="Select Markdown files instead of tracked Markdown")]
[doc("Check Markdown documentation")]
[group("lint")]
markdown *paths: (tools::ensure "markdownlint-cli2") (files "markdownlint-cli2" markdownlint ["*.md"] paths)

[arg("locked", long, value="--locked", help="Require the existing lockfile for Clippy")]
[arg("keep-going", long, value="--keep-going", help="Continue checking independent packages after Clippy errors")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the diagnostic format for both linters")]
[doc("Lint Rust with strict Clippy followed by tydi")]
[group("lint")]
rust locked=false packages=[] message-format="human" keep-going=false: (clippy locked packages message-format keep-going) && (tydi packages message-format)

[arg("paths", help="Select shell scripts instead of tracked scripts")]
[doc("Check shell scripts")]
[group("lint")]
shell *paths: (tools::ensure "shellcheck") (files "shellcheck" shellcheck ["*.sh"] paths)

[arg("paths", help="Select workspace-relative Rust paths or Cargo.toml files instead of packages")]
[arg("rules", long="rule", multiple, help="Select an enabled category.rule (repeatable)")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("deny-warnings", long, value="--deny-warnings", help="Fail on advisories as well as errors")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the tydi report format")]
[doc("Check Typhon source and manifest conventions")]
[group("lint")]
[working-directory(root_dir)]
tydi packages=[] message-format="human" rules=[] deny-warnings=false *paths:
    {{ info(banner("tydi lint", args_label(paths, cargo_scope_label(packages)))) }}

    {{ cargo }} run --quiet --locked --release --package tydi -- lint \
      {{ (!paths || packages) && cargo_scope(packages) }} \
      {{ quote([deny-warnings, message_args(message-format)]) }} {{ prepend("--rule ", quote(rules)) }} -- {{ quote(paths) }}

    {{ info(done_msg()) }}

[arg("paths", help="Select YAML files instead of tracked YAML")]
[doc("Check YAML configuration and workflows")]
[group("lint")]
yaml *paths: (tools::ensure "yamllint") (files "yamllint" yamllint ["*.yaml", "*.yml", ".yamllint"] paths)
