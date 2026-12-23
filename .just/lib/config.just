set lazy
set lists
set no-cd
set no-exit-message
set quiet
set shell := ["bash", "-euo", "pipefail", "-c"]
set unstable

import "functions.just"
import "tools.just"

# Only tools::sync may provision a missing toolchain, after confirmation.
export RUSTUP_AUTO_INSTALL := "0"

# These match the values produced by Just's flag arguments in list mode.
true := "true"
false := []

# Only rustfmt uses nightly. Rustup selects the workspace compiler.
rustfmt_toolchain := "nightly-2026-12-08"

ci := env("CI", "false") =~ "^(true|1)$"
platform := os() == "macos" && "darwin" || os()
architecture := arch() == "aarch64" && "arm64" || "amd64"

root_dir := justfile_directory()
tools_dir := root_dir / ".tools"
tools_bin_dir := tools_dir / "bin"
packages_dir := tools_dir / "packages"
