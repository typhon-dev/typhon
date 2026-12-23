label_blue := split(style(["stderr", "blue"]))
label_reset := label_blue && NORMAL

# ---------------------------------------------------------------------------
# Custom functions
# ---------------------------------------------------------------------------

# Brackets distinguish an explicit selection from the unqualified default label.
args_label(args, default) := args && f"[{{ join_list(colored_args(args), ", ") }}]" || default

# Keep the scope beside the command and leave native tool output unmodified.
banner(action, target) := f"{{ frame("╭─") }} Running {{ style(["stderr", "bold", "cyan"], join_list(action, " ")) }} on {{ target }}"

# Resolve a stable checkout-local path before the executable exists.
binary(tool) := tools_bin_dir / tool

# Each package is shell-quoted before its flag is added; the workspace flag needs no value.
cargo_scope(packages) := packages && prepend("--package ", quote(packages)) || "--workspace"

# An omitted package selection refers to the entire Cargo workspace.
cargo_scope_label(packages) := args_label(packages, "the workspace")

# Reset each item before its separator, leaving unstyled arguments untouched.
colored_args(args) := label_blue && prepend(label_blue, append(label_reset, args)) || args

# Leave a blank line before the next operation in a composed workflow.
done_msg() := [f"{{ frame("╰─") }} {{ style(["stderr", "bold", "green"], "✓ DONE") }}", ""]

# Explicit paths bypass Git, including when they name untracked files.
files_label(paths, patterns) := args_label(paths, []) || tracked_label(patterns, tracked_count(patterns))

# Dim the box drawing independently of the command and target colors.
frame(text) := style(["stderr", "dim"], text)

# Print each line literally on stderr, leaving stdout available for tool output.
info(lines) := f"printf '%s\\n' {{ join_list(quote(lines), " ") }} >&2"

# CI uses its pre-provisioned PATH; developer checkouts never fall back to global tools.
managed_tool(tool) := ci && require(tool) || binary(tool)

# Cargo only needs a format argument when the caller overrides its native output.
message_args(format) := format && ["--message-format", format]

# Only a missing local executable expands an installation dependency.
missing(tool) := !(ci && require(tool) || which(binary(tool))) && tool

# Release URLs use the distribution tag, not the local installation path.
release(repo, tag, file) := f"https://github.com/{{ repo }}/releases/download/{{ tag }}/{{ file }}"

# Count and execute against the same root even when invoked from a nested crate.
tracked_args(patterns, options) := [git] ++ quote(["-C", root_dir, "ls-files", options, "--", patterns])

# Without -z, Git escapes embedded newlines and prints one line per tracked path.
tracked_count(patterns) := trim(shell(f"{{ join_list(tracked_args(patterns, []), " ") }} | wc -l"))

# Preserve path boundaries and skip the tool when Git finds no matches.
tracked_files(patterns) := tracked_args(patterns, "-z") ++ ["| xargs -0 -r"]

# Dry runs show the pathspecs without printing an unevaluated shell expression.
tracked_label(patterns, count) := f"{{ join_list([count =~ "^[0-9]+$" && count, "tracked"], " ") }} {{ count == "1" && "file" || "files" }} matching {{ join_list(colored_args(quote(patterns)), " ") }}"
