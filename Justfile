import ".just/lib/config.just"

# ---------------------------------------------------------------------------
# Public modules
# ---------------------------------------------------------------------------

[doc("Build and check Rust workspace artifacts")]
[group("submodules")]
mod build ".just/modules/build.just"

[doc("Inspect dependencies and enforce workspace policy")]
[group("submodules")]
mod deps ".just/modules/deps.just"

[doc("Format workspace files in place by default")]
[group("submodules")]
mod format ".just/modules/format.just"

[doc("Run static analysis and lint checks")]
[group("submodules")]
mod lint ".just/modules/lint.just"

[doc("Launch Typhon and inspect source files")]
[group("submodules")]
mod run ".just/modules/run.just"

[doc("Run tests and compiler testing reports")]
[group("submodules")]
mod test ".just/modules/test.just"

[doc("Inspect the development environment")]
[group("submodules")]
mod tools ".just/modules/tools.just"

# ---------------------------------------------------------------------------
# Top-level recipes and aliases
# ---------------------------------------------------------------------------

[default]
_: && (list-module "build") (list-module "deps") (list-module "format") (list-module "lint") (list-module "run") (list-module "test") (list-module "tools")
    just --list

[doc("Check formatting, then run locked checks, builds, tests, lints and policy")]
[group("quality")]
verify: format::check (build::check "--locked") (build::debug "--locked") (test::workspace "--locked" "--no-fail-fast") lint::actions lint::markdown (lint::rust "--locked") lint::shell lint::yaml deps::check

[private]
list-module module:
    echo && just --list-heading="" --list-prefix="        " --list "{{ module }}"

alias check := build::check
alias clean := build::clean
alias doctor := tools::doctor
alias repl := run::repl
