import "../lib/config.just"

# ---------------------------------------------------------------------------
# Variables
# ---------------------------------------------------------------------------

# The same constant patterns validate CLI arguments and define dependency lists.
archive_names := "actionlint|shellcheck|yamllint"
cargo_names := "cargo-deny|taplo"
host_names := "bash|cargo|curl|git|node|npm|rustup|tar"
npm_names := "markdownlint-cli2|prettier"
local_names := f"{{ archive_names }}|{{ cargo_names }}|{{ npm_names }}"
prerequisites := split(host_names, "|")
local_tools := split(local_names, "|")
all_tools := prerequisites ++ local_tools

actionlint_version := "1.7.12"
deny_version := "0.21.0"
markdownlint_version := "0.18.1"
nodejs_minimum_version := "22"
prettier_version := "3.9.6"
shellcheck_version := "0.12.0"
taplo_version := "0.10.0"
yamllint_version := "1.38.0"

# ShellCheck uses Rust's architecture spelling and a nested archive member.
actionlint_file := f"actionlint_{{ actionlint_version }}_{{ platform }}_{{ architecture }}.tar.gz"
shellcheck_file := f"shellcheck-v{{ shellcheck_version }}.{{ platform }}.{{ arch() }}.tar.gz"
yamllint_file := f"go-yamllint_{{ yamllint_version }}_{{ platform }}_{{ architecture }}.tar.gz"

actionlint_url := release("rhysd/actionlint", f"v{{ actionlint_version }}", actionlint_file)
shellcheck_url := release("koalaman/shellcheck", f"v{{ shellcheck_version }}", shellcheck_file)
yamllint_url := release("wasilibs/go-yamllint", f"v{{ yamllint_version }}", yamllint_file)
fetch_options := ["--disable", "--fail", "--silent", "--show-error", "--location", "--proto", "=https", "--proto-redir", "=https"]
terminal := shell("test -t 0 && test -t 2 && echo interactive || echo redirected")
executing := terminal =~ "^(interactive|redirected)$"

# Keep the workspace toolchain file authoritative for the compiler and its components.
toolchain := read(root_dir / "rust-toolchain.toml")
compiler := replace_regex(toolchain, '(?s).*\bchannel\s*=\s*"([^"]+)".*', "$1")
components := replace_regex(toolchain, '(?s).*\bcomponents\s*=\s*\[([^]]+)\].*', "$1")
compiler_tools := ["cargo", "rustc"] ++ split(replace_regex(components, '[",]', " "))

llvm_prefix := env("LLVM_SYS_231_PREFIX", false)
llvm_config := quote(llvm_prefix && split(llvm_prefix) && (llvm_prefix / "bin" / "llvm-config") || compatible("llvm-config-23") || compatible("llvm-config-23.1") || "llvm-config")

# ---------------------------------------------------------------------------
# Custom functions
# ---------------------------------------------------------------------------

# Extract only the named executable, never an entire release tree.
archive_member(tool) := tool == "shellcheck" && f"shellcheck-v{{ shellcheck_version }}" / tool || tool

# Ignore incompatible PATH candidates when no explicit LLVM prefix is set.
compatible(name) := which(name) && shell('"$1" --version 2>/dev/null || :', name) =~ '^23\.1\.' && name

# Clippy's component name differs from its executable name.
component(channel, name) := shell(f'RUSTUP_AUTO_INSTALL=0 {{ rustup }} which --toolchain "$1" "$2" 2>/dev/null || echo missing', channel, name == "clippy" && "cargo-clippy" || name)

# The CLI prints its version on help (status 2); --version is interpreted as a glob.
help_version(path) := shell('out=$("$1" --help 2>/dev/null) || test $? = 2 && printf "%s" "$out" || echo broken', path)

# A dry run never executes shell probes and must not report imaginary mismatches.
observed(tool, path) := executing && (!path_exists(path) && "missing" || !which(path) && "non-executable" || parse_version(tool, version_output(tool, path)))

# The first line identifies the program except for ShellCheck's version field.
parse_version(tool, output) := output =~ version_pattern(tool) && replace_regex(output, version_pattern(tool), "$1") || "broken"

# Skip current tools independently, without assembling a batch of repairs.
pending(tool) := assert(version(tool) =~ '^[0-9]+\.[0-9]+\.[0-9]+$', f"Invalid pinned version for {{ tool }}") && observed(tool, binary(tool)) != version(tool) && tool

# Confirmation precedes dependencies, so reject unattended requests before selecting it.
request(tool) := executing && assert(!ci && terminal == "interactive", f"Use an interactive local terminal: just tools::{{ tool == "rust" && "sync" || f"install {{ tool }}" }}") && tool

# Select the official release for an archive-backed tool.
url(tool) := [tool == "actionlint" && actionlint_url, tool == "shellcheck" && shellcheck_url, tool == "yamllint" && yamllint_url]

# Prerequisites have no managed version and expand no verification dependency.
version(tool) := [tool == "actionlint" && actionlint_version, tool == "cargo-deny" && deny_version, tool == "markdownlint-cli2" && markdownlint_version, tool == "prettier" && prettier_version, tool == "shellcheck" && shellcheck_version, tool == "taplo" && taplo_version, tool == "yamllint" && yamllint_version]

# Discard output from a failed command, even when it happens to contain the expected version.
version_output(tool, path) := tool == "markdownlint-cli2" && help_version(path) || shell('out=$("$1" --version 2>/dev/null) && printf "%s" "$out" || echo broken', path)

# Match complete version fields, not prefixes of a longer version or a pre-release.
version_pattern(tool) := tool == "shellcheck" && '(?s)^.*\nversion: ([0-9.]+)\n.*$' || tool == "markdownlint-cli2" && '(?s)^markdownlint-cli2 v([0-9.]+) \(markdownlint [^\n]*\n.*$' || '(?s)^(?:taplo |cargo-deny |yamllint )?([0-9.]+)(?:\n.*)?$'

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Verify the development environment")]
[group("tools")]
_: doctor

[arg("tools", pattern=f"{{ host_names }}|{{ local_names }}", help="Select tools instead of the full environment")]
[arg("strict", long, flag, help="Fail on unavailable or mismatched managed tools")]
[doc("Verify prerequisites and report managed tool versions")]
[group("tools")]
doctor strict *tools=all_tools: *(environment *(tools == all_tools && just)) && (report tools strict)
    {{ info(banner("environment checks", tools == all_tools && "the workspace" || args_label(tools, "the workspace"))) }}

[arg("tool", pattern=f"all|{{ local_names }}", help="Select one development tool or all tools")]
[doc("Install or update pinned development tools")]
[group("tools")]
install tool="all": supported *(confirm *request(tool))

[doc("Verify LLVM 23.1 discovery")]
[group("tools")]
llvm:
    {{ info(banner("LLVM checks", "the workspace")) }}

    version=$({{ llvm_config }} --version) && [[ $version == 23.1.* ]] && \
      printf 'LLVM %s: %s\n' "$version" {{ llvm_config }} || \
      { echo 'LLVM 23.1 required; check LLVM_SYS_231_PREFIX' >&2; exit 1; }

    {{ llvm_config }} --link-shared --libs core > /dev/null

    {{ info(done_msg()) }}

[doc("Verify the workspace compiler and pinned formatter")]
[group("tools")]
rust: && (components compiler)
    {{ info(banner("Rust checks", "the workspace")) }}

[doc("Prepare the checkout and verify all prerequisites and tools")]
[group("tools")]
setup: *(prerequisite *prerequisites) llvm sync install (doctor true)

[doc("Synchronize Rust toolchains and fetch locked dependencies")]
[group("tools")]
sync: *(synchronize compiler *compiler_tools) (synchronize rustfmt_toolchain "rustfmt") rust dependencies

[doc("Display tool versions and executable paths")]
[group("tools")]
versions: && (report all_tools)
    {{ info(banner("tool versions", "the workspace")) }}

    {{ just }} --version
    {{ git }} --version

# ---------------------------------------------------------------------------
# Private helpers
# ---------------------------------------------------------------------------

[doc("Install a locked Cargo package in this checkout")]
[private]
[working-directory(root_dir)]
cargo tool:
    {{ info(banner("cargo install", colored_args(f"{{ tool }} {{ version(tool) }}"))) }}

    {{ cargo }} install --locked --quiet --force --root {{ quote(tools_dir) }} \
      --version {{ quote(f"={{ version(tool) }}") }} {{ quote(tool == "taplo" && "taplo-cli" || tool) }}

[doc("Check a prerequisite or report a managed version")]
[private]
check tool strict=false: *(prerequisite *(!version(tool) && tool)) *(runtime *(tool =~ npm_names && tool)) *(verify tool *version(tool) strict true)

[doc("Verify the compiler components and the separate nightly formatter")]
[private]
components channel: *(probe channel *compiler_tools) (probe rustfmt_toolchain "rustfmt")
    {{ info(done_msg()) }}

[confirm(f"Install {{ tool == "all" && "all developer tools" || tool }} in .tools?")]
[doc("Confirm installation of the selected development tools")]
[private]
confirm tool: *(provision *(tool == "all" && local_tools || tool))

[doc("Extract one release executable before verifying and publishing it")]
[private]
download tool part=f"{{ binary(tool) }}.{{ uuid() }}.part": (mkdir tools_bin_dir) && (publish tool part)
    {{ info(banner("download", colored_args(f"{{ tool }} {{ version(tool) }}"))) }}

    part={{ quote(part) }}; trap 'rm -f "$part"; exit 130' INT TERM HUP; \
      {{ curl }} {{ quote(fetch_options) }} {{ quote(url(tool)) }} | \
      {{ tar }} -xOzf - {{ quote(archive_member(tool)) }} > "$part" && \
      chmod 755 "$part" || { rm -f "$part"; exit 1; }

[doc("Install only a missing executable and require the pinned version")]
[private]
ensure tool: *(runtime *(tool =~ npm_names && tool)) *(install *missing(tool)) && (verify tool version(tool) true)

[doc("Verify the workspace toolchains and backend")]
[private]
environment executable: rust llvm
    {{ executable }} --version

[doc("Create an installation directory when needed")]
[private]
mkdir directory:
    mkdir -p {{ quote(directory) }}

[doc("Install a pinned npm package without changing the global prefix")]
[private]
[working-directory(root_dir)]
npm tool prefix=(packages_dir / tool): (runtime tool) (mkdir tools_bin_dir)
    {{ info(banner("npm install", colored_args(f"{{ tool }} {{ version(tool) }}"))) }}

    {{ npm }} install --global --prefix {{ quote(prefix) }} --ignore-scripts \
      --no-audit --no-fund --no-package-lock {{ quote(f"{{ tool }}@{{ version(tool) }}") }}
    ln -sf {{ quote(prefix / "bin" / tool) }} {{ quote(binary(tool)) }}

[doc("Resolve a required host executable")]
[private]
prerequisite tool: *(runtime *(tool == "node" && tool))
    printf '%s: %s\n' {{ quote([tool, require(tool)]) }}

[doc("Probe a Rust component without activating its toolchain")]
[private]
probe channel name path=component(channel, name):
    test -x {{ quote(path) }} || { echo {{ quote(f"Missing {{ name }} for {{ channel }}; run just tools::sync") }} >&2; exit 1; }
    {{ quote(path) }} --version

[doc("Select the installer only when the pinned version is unavailable")]
[private]
provision tool needed=pending(tool): *(download *(needed =~ archive_names && needed)) *(cargo *(needed =~ cargo_names && needed)) *(npm *(needed =~ npm_names && needed)) *(verify *needed version(tool) true)
    {{ info(needed && done_msg() || f"{{ tool }} is already current") }}

[doc("Publish a verified executable with a same-filesystem rename")]
[private]
publish tool part actual=observed(tool, part):
    test {{ quote(actual) }} = {{ quote(version(tool)) }} || \
      { rm -f {{ quote(part) }}; {{ info(f"{{ tool }}: expected {{ version(tool) }}, downloaded {{ actual }}") }}; exit 1; }
    mv -f {{ quote([part, binary(tool)]) }}

[doc("Report requested tools without installing them")]
[private]
report tools strict=false: *(check *tools strict)
    {{ info(done_msg()) }}

[doc("Check the minimum Node.js version")]
[private]
runtime tool:
    version=$({{ node }} --version) && [[ $version =~ ^v([0-9]+)\. ]] && \
      (( BASH_REMATCH[1] >= {{ nodejs_minimum_version }} )) || \
      { echo {{ quote(f"{{ tool }} requires Node.js {{ nodejs_minimum_version }} or newer") }} >&2; exit 1; }

[doc("Validate the distribution platform")]
[private]
supported:
    {{ assert(os() =~ "^(macos|linux)$" && arch() =~ "^(aarch64|x86_64)$", "Expected macOS or Linux on ARM64 or x86-64") }}

[doc("Select Rustup only for a missing pinned toolchain or component")]
[private]
synchronize channel name: *(toolchain *(component(channel, name) == "missing" && request("rust") && channel))

[confirm(f"Install missing components of {{ channel }} in shared Rustup?")]
[doc("Provision only the selected Rust toolchain without changing defaults")]
[private]
toolchain channel:
    {{ info(banner("rustup toolchain install", channel)) }}

    {{ rustup }} toolchain install {{ quote(channel) }} --no-self-update --profile minimal \
      --component {{ quote(channel == compiler && replace_regex(components, '[" ]', "") || "rustfmt") }}

    {{ info(done_msg()) }}

[doc("Compare the executable's exact reported version with its pin")]
[private]
verify tool expected strict=false report=false path=managed_tool(tool) actual=observed(tool, path):
    {{ report && actual == expected && info(f"{{ tool }}: {{ actual }} (expected {{ expected }}) {{ path }}") }}
    {{ actual && actual != expected && info(f"{{ tool }}: expected {{ expected }}, observed {{ actual }} at {{ path }}. {{ ci && "Provision the pinned version on PATH" || f"Run just tools::install {{ tool }}" }}") }}
    {{ strict && actual && actual != expected && "false" }}
