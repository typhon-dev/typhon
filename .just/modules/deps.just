import "../lib/config.just"

[private]
mod tools "tools.just"

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Display the workspace dependency graph")]
[group("deps")]
_: tree

[arg("category", pattern="all|advisories|bans|licenses|sources", help="Select a dependency policy check")]
[doc("Check all locked dependency policies or one category")]
[group("deps")]
[working-directory(root_dir)]
check category="all": (tools::ensure "cargo-deny")
    {{ info(banner("cargo-deny check", category == "all" && "the workspace" || colored_args(category))) }}

    {{ deny }} --locked check --warn banned --hide-inclusion-graph {{ quote(category != "all" && category) }}

    {{ info(done_msg()) }}

[doc("Display duplicate dependency versions")]
[group("deps")]
[working-directory(root_dir)]
duplicates:
    {{ info(banner("cargo tree", "duplicate dependencies")) }}

    {{ cargo }} tree --duplicates

    {{ info(done_msg()) }}

[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[doc("Display normal dependencies and their enabled features")]
[group("deps")]
[working-directory(root_dir)]
features packages=[]:
    {{ info(banner("cargo tree", f"features for {{ cargo_scope_label(packages) }}")) }}

    {{ cargo }} tree --edges normal,features {{ cargo_scope(packages) }}

    {{ info(done_msg()) }}

[doc("Fetch locked workspace dependencies")]
[group("deps")]
fetch: dependencies

[arg("packages", long="package", short, multiple, help="Select a workspace package (repeatable)")]
[doc("Display the dependency graph")]
[group("deps")]
[working-directory(root_dir)]
tree packages=[]:
    {{ info(banner("cargo tree", cargo_scope_label(packages))) }}

    {{ cargo }} tree {{ cargo_scope(packages) }}

    {{ info(done_msg()) }}
