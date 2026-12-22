# Host prerequisites
bash := quote(require("bash"))
cargo := quote(require("cargo"))
curl := quote(require("curl"))
git := quote(require("git"))
just := quote(just_executable())
node := quote(require("node"))
npm := quote(require("npm"))
rustup := quote(require("rustup"))
tar := quote(require("tar"))

# Managed executables may not exist until the consumer's ensure dependency has run.
actionlint := quote(managed_tool("actionlint"))
deny := quote(managed_tool("cargo-deny"))
markdownlint := quote(managed_tool("markdownlint-cli2"))
prettier := quote(managed_tool("prettier"))
shellcheck := quote(managed_tool("shellcheck"))
taplo := quote(managed_tool("taplo"))
yamllint := quote(managed_tool("yamllint"))

# ---------------------------------------------------------------------------
# Private helpers
# ---------------------------------------------------------------------------

[doc("Fetch the locked workspace dependencies")]
[private]
[working-directory(root_dir)]
dependencies:
    {{ info(banner("cargo fetch", "the workspace")) }}

    {{ cargo }} fetch --locked

    {{ info(done_msg()) }}

[doc("Validate an explicit workspace file before invoking the tool")]
[private]
[working-directory(root_dir)]
file path:
    [[ {{ quote(path) }} != -* && -f {{ quote(path) }} ]] || \
      { printf 'Expected a file path: %s\n' {{ quote(path) }} >&2; exit 1; }

[doc("Run a tool on explicit files or matching tracked files")]
[private]
[working-directory(root_dir)]
files label tool patterns=[] paths=[] options=[] target=[]: *(file *paths)
    {{ info(banner(label, target || files_label(paths, patterns))) }}

    {{ !paths && tracked_files(patterns) }} \
      {{ [tool] ++ quote([options, paths]) }}

    {{ info(done_msg()) }}
