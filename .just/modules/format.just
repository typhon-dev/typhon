import "../lib/config.just"

[private]
mod tools "tools.just"

# ---------------------------------------------------------------------------
# Variables
# ---------------------------------------------------------------------------

# The explicit inventory includes untracked definitions but excludes local overrides.
libraries := ["config", "functions", "tools"]
modules := ["build", "deps", "format", "lint", "run", "test", "tools"]
justfiles := ["Justfile"] ++ (".just" / "lib" / append(".just", libraries)) ++ (".just" / "modules" / append(".just", modules))

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Format all supported workspace files in place")]
[group("format")]
_: just markdown rust toml yaml

[doc("Check all supported formatting without writing files")]
[group("format")]
check: (just true) (markdown true) (rust true) (toml true) (yaml true)

[arg("paths", help="Select Justfiles instead of the full task definition set")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format Justfiles")]
[group("format")]
just check *paths: (files ["just", check && "--check", "--fmt-files"] just [] (paths || justfiles) [check && "--check", "--fmt-files"] (!paths && f"{{ len(justfiles) }} Justfiles"))

[arg("paths", help="Select Markdown files instead of tracked Markdown")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format Markdown documents")]
[group("format")]
markdown check *paths: (documents ["*.md"] check paths)

[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format Rust with pinned rustfmt followed by tydi")]
[group("format")]
rust check packages=[]: (rustfmt check packages) && (tydi check packages)

[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format Rust with the pinned nightly formatter")]
[group("format")]
[working-directory(root_dir)]
rustfmt check packages=[]:
    {{ info(banner(["cargo fmt", check && "--check"], cargo_scope_label(packages))) }}

    {{ cargo }} +{{ rustfmt_toolchain }} fmt \
      {{ packages && cargo_scope(packages) || "--all" }} \
      {{ quote(check && ["--", "--check"]) }}

    {{ info(done_msg()) }}

[arg("paths", help="Select TOML files instead of tracked TOML")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format TOML configuration")]
[group("format")]
toml check *paths: (tools::ensure "taplo") (files ["taplo format", check && "--check"] taplo ["*.toml"] paths ["format", check && "--check"])

[arg("paths", help="Select workspace-relative Rust files or directories instead of packages")]
[arg("diff", long, value="--diff", help="Include a spacing preview in short or JSON output (requires --check)")]
[arg("rules", long="rule", multiple, help="Select an enabled category.rule (repeatable)")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("deny-warnings", long, value="--deny-warnings", help="Fail on advisories as well as errors")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the tydi report format")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format Typhon-specific Rust spacing")]
[group("format")]
[working-directory(root_dir)]
tydi check packages=[] message-format="human" rules=[] deny-warnings=false diff=false *paths:
    {{ info(banner(["tydi fmt", check && "--check"], args_label(paths, cargo_scope_label(packages)))) }}

    {{ cargo }} run --quiet --locked --release --package tydi -- fmt {{ quote(check && ["--check"]) }} \
      {{ (!paths || packages) && cargo_scope(packages) }} \
      {{ quote([deny-warnings, diff, message_args(message-format)]) }} {{ prepend("--rule ", quote(rules)) }} -- {{ quote(paths) }}

    {{ info(done_msg()) }}

[arg("paths", help="Select YAML files instead of tracked YAML")]
[arg("check", long, flag, help="Check without writing files")]
[doc("Format YAML configuration and workflows")]
[group("format")]
yaml check *paths: (documents ["*.yaml", "*.yml", ".yamllint"] check paths)

# ---------------------------------------------------------------------------
# Private helpers
# ---------------------------------------------------------------------------

[doc("Run Prettier on the selected document type")]
[private]
documents patterns check=false paths=[] mode=(check && "--check" || "--write"): (tools::ensure "prettier") (files ["prettier", mode] prettier patterns paths mode)
