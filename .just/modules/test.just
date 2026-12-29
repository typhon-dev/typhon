import "../lib/config.just"

# ---------------------------------------------------------------------------
# Variables
# ---------------------------------------------------------------------------

advisory_script := root_dir / "tools" / "compiler-testing-advisory.sh"

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Run workspace tests including doctests")]
[group("test")]
_: workspace

[arg("scope", long, pattern="parser|workspace", help="Override the parser scope for rstest-names only")]
[arg("report", pattern="all|rstest-names|snapshot-churn", help="Select a compiler testing report")]
[doc("Run compiler testing advisory reports")]
[group("test")]
[working-directory(root_dir)]
advisory report="all" scope=[]:
    {{ assert(!scope || report == "rstest-names", "--scope requires rstest-names") }}
    {{ info(banner("advisory reports", report == "all" && "compiler tests" || colored_args(report))) }}

    {{ bash }} {{ quote(advisory_script) }} {{ quote(report) }} {{ quote(scope && ["--scope", scope]) }}

    {{ info(done_msg()) }}

[arg("no-run", long, value="--no-run", help="Compile without running")]
[doc("Build or run the parser benchmark")]
[group("test")]
[working-directory(root_dir)]
bench no-run=false:
    {{ info(banner("cargo bench", colored_args("typhon-parser"))) }}

    {{ cargo }} bench --locked --package typhon-parser --bench parser {{ quote(no-run) }}

    {{ info(done_msg()) }}

[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[doc("Run documentation tests")]
[group("test")]
doc packages=[] locked=false: (suite packages ["--doc"] locked)

[arg("target", long, help="Select an integration test target (required)")]
[arg("filter", long, help="Match test names containing this text")]
[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("no-run", long, value="--no-run", help="Compile without running")]
[arg("ignored", long, value="--ignored", help="Run only ignored tests")]
[arg("nocapture", long, value="--nocapture", help="Show test output as it is produced")]
[arg("packages", long="package", short, multiple, help="Select a workspace package (required, repeatable)")]
[doc("Run a named integration test target")]
[group("test")]
integration packages target filter=[] locked=false ignored=false nocapture=false no-run=false: (suite packages ["--test", target] [locked, no-run] filter ignored nocapture)

[arg("packages", help="Select one or more workspace packages")]
[arg("filter", long, help="Match test names containing this text")]
[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("no-run", long, value="--no-run", help="Compile without running")]
[arg("ignored", long, value="--ignored", help="Run only ignored tests")]
[arg("nocapture", long, value="--nocapture", help="Show test output as it is produced")]
[arg("no-fail-fast", long, value="--no-fail-fast", help="Continue across failing targets")]
[doc("Run tests for selected workspace packages")]
[group("test")]
package filter=[] locked=false no-fail-fast=false ignored=false nocapture=false no-run=false +packages: (suite packages [] [locked, no-fail-fast, no-run] filter ignored nocapture)

[arg("filter", long, help="Match test names containing this text")]
[arg("locked", long, value="--locked", help="Require the existing lockfile")]
[arg("no-run", long, value="--no-run", help="Compile without running")]
[arg("ignored", long, value="--ignored", help="Run only ignored tests")]
[arg("nocapture", long, value="--nocapture", help="Show test output as it is produced")]
[arg("no-fail-fast", long, value="--no-fail-fast", help="Continue across failing targets")]
[doc("Run all workspace tests including doctests")]
[group("test")]
workspace locked=false no-fail-fast=false filter=[] ignored=false nocapture=false no-run=false: (suite [] [] [locked, no-fail-fast, no-run] filter ignored nocapture)

# ---------------------------------------------------------------------------
# Private helpers
# ---------------------------------------------------------------------------

[doc("Run the selected tests with Cargo and test harness options separated")]
[private]
[working-directory(root_dir)]
suite packages=[] selection=[] options=[] filter=[] ignored=false nocapture=false:
    {{ info(banner("cargo test", cargo_scope_label(packages))) }}

    {{ cargo }} test {{ cargo_scope(packages) }} {{ quote(selection) }} \
      {{ quote([options, filter]) }} \
      {{ quote((ignored || nocapture) && ["--", ignored, nocapture]) }}

    {{ info(done_msg()) }}
