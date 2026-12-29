import "../lib/config.just"

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Build the workspace in debug mode")]
[group("build")]
_: debug

[arg("target", long, help="Select a compilation target (otherwise Cargo uses its configuration or the host)")]
[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("verbose", long, short, value="--verbose", help="Show detailed output")]
[arg("all-targets", long, value="--all-targets", help="Check all targets including tests and examples")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the Cargo diagnostic format")]
[doc("Type-check the workspace or selected packages")]
[group("build")]
check locked=false packages=[] target=[] message-format="human" verbose=false all-targets=false: (compile ["check"] packages target message-format [locked, verbose, all-targets])

[confirm("Remove Cargo build artifacts for this workspace?")]
[doc("Remove Cargo build artifacts")]
[group("build")]
[working-directory(root_dir)]
clean:
    {{ info(banner("cargo clean", colored_args(root_dir))) }}

    {{ cargo }} clean

    {{ info(done_msg()) }}

[arg("target", long, help="Select a compilation target (otherwise Cargo uses its configuration or the host)")]
[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("verbose", long, short, value="--verbose", help="Show detailed output")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the Cargo diagnostic format")]
[doc("Build debug artifacts for the workspace or selected packages")]
[group("build")]
debug locked=false packages=[] target=[] message-format="human" verbose=false: (compile ["build"] packages target message-format [locked, verbose])

[arg("open", long, value="--open", help="Open the generated documentation in a browser")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[doc("Build locked API documentation without dependencies")]
[group("build")]
[working-directory(root_dir)]
doc packages=[] open=false:
    {{ info(banner("cargo doc", cargo_scope_label(packages))) }}

    {{ cargo }} doc --no-deps --locked {{ cargo_scope(packages) }} {{ quote(open) }}

    {{ info(done_msg()) }}

[arg("target", long, help="Select a compilation target (otherwise Cargo uses its configuration or the host)")]
[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("verbose", long, short, value="--verbose", help="Show detailed output")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[arg("message-format", long, short, pattern="human|short|json", help="Select the Cargo diagnostic format")]
[doc("Build optimized artifacts for the workspace or selected packages")]
[group("build")]
release locked=false packages=[] target=[] message-format="human" verbose=false: (compile ["build", "--release"] packages target message-format [locked, verbose])

# ---------------------------------------------------------------------------
# Private helpers
# ---------------------------------------------------------------------------

[doc("Run a Cargo build or check for the selected packages and target")]
[private]
[working-directory(root_dir)]
compile command packages=[] target=[] message-format="human" options=[]:
    {{ info(banner(["cargo", command], cargo_scope_label(packages))) }}

    {{ cargo }} {{ quote(command) }} {{ cargo_scope(packages) }} \
      {{ quote(target && ["--target", target]) }} {{ quote(message_args(message-format)) }} {{ quote(options) }}

    {{ info(done_msg()) }}
