# Justfile conventions

Treat [the root Justfile](../../Justfile) as Typhon's developer-facing command-line interface. Keep
commands discoverable, predictable, and composable. The
[development commands](../../CONTRIBUTING.md#development-commands) remain canonical. Just is
optional; the recipes target Just 1.60.0. `set unstable` enables lists and custom functions in that
version, not a different Rust compiler.

## Content organization

Keep discovery, module declarations, cross-module workflows, and aliases at the root. Put each
public namespace in `.just/modules/`. The three libraries in `.just/lib/` have distinct roles:

- [config.just](../../.just/lib/config.just) owns shared settings, boolean values, and the formatter
  pin.
- [functions.just](../../.just/lib/functions.just) owns shared functions for paths, release URLs,
  arguments, file selection, and output formatting.
- [tools.just](../../.just/lib/tools.just) owns executable resolution and shared tool recipes.

Import only `../lib/config.just` in each module. Its sibling imports bring the shared functions and
executable declarations into that module’s scope. Functions that only interpret a module's private
configuration may live beside it. For example, `version`, `url`, and `archive_member` belong with
the distribution data in the [tools module](../../.just/modules/tools.just). Move computations
shared across modules into the functions library.

Just owns the workflows. Use variables for data, functions for computations, private recipes for
operations, and dependencies for ordering. Ordinary recipe lines may run tools, parse a version, or
move a file. Do not implement workflows with standalone scripts, `[script]` attributes, shebang
recipes, heredoc programs, embedded shell applications, command dispatchers, or nested interpreter
calls. Existing independent tools such as the
[compiler advisory utility](../../tools/compiler-testing-advisory.sh) remain valid commands.

Use this section order, omitting sections without declarations:

1. Optional file header and conventions
2. Settings
3. Imports and private module declarations
4. Environment variables and exports
5. Variables and tool declarations
6. Custom functions
7. Public module declarations
8. Public recipes, starting with the default recipe
9. Private helper recipes
10. Aliases

Group related definitions. Alphabetize within groups unless execution order or readability dictates
otherwise.

## Section headings

Use a three-line banner with a sentence-case title for major sections. Leave a blank line before and
after it. Every public module uses `Public recipes`, even in short files. Use `Variables` before
module-specific variables and `Private helpers` before private recipes. Omit empty sections.

Use single-line comments for subsections. Omit file-level comments unless a comment block explains a
constraint or design decision that is not apparent from the declarations. Avoid obvious summaries
and instructions to maintainers.

```just
# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------
```

## Naming

Strongly prefer a single lowercase word for both public and private recipes. Use namespace context:
`build::release`, not `build::build-release`, and `cargo`, not `install-cargo`, inside the tools
module. Use kebab-case only when one word would be ambiguous or materially less clear.

| Construct                           | Convention                   | Example               |
| ----------------------------------- | ---------------------------- | --------------------- |
| Multiword recipes and parameters    | Lowercase kebab-case         | `no-fail-fast`        |
| Variables and custom functions      | Lowercase snake case         | `cargo_scope_label`   |
| Constants and environment variables | Uppercase snake case         | `LLVM_SYS_181_PREFIX` |
| Groups                              | Short lowercase domain names | `test`                |
| Aliases                             | Short familiar commands      | `repl`                |
| Default recipes                     | Single underscore            | `_`                   |

Use `[private]` on every implementation-only recipe and module. Never prefix a helper with an
underscore. Reserve `_` for explicit defaults.

## Formatting and whitespace

- Use four spaces for recipe bodies, never tabs. Indent shell continuation lines two more spaces
  after a trailing `\`. Separate logical steps with blank lines.
- Separate top-level definitions with one blank line. Keep closely related assignments together. Do
  not vertically align operators. Use `name := value`, double-quoted strings by default, and spaces
  inside `{{ variable }}`.
- Accept the formatter's single-line recipe signatures. Do not manually split them.

## Recipe attributes and documentation

Put each attribute on its own line directly above the signature. Order the default or platform
attribute first, then `[arg]` declarations, `[doc]`, and `[group]`. Document every public recipe.
Recipe descriptions belong in `[doc("...")]` attributes, not freestanding comments, including when
documenting private helpers. Use concise, imperative sentence case without a trailing period.
Describe the result, not the implementation. Group related recipes consistently so their purpose is
clear in `just --list`.

## Module declarations

Declare public modules alphabetically with a purpose statement and the `submodules` group.

```just
[doc("Build and check Rust workspace artifacts")]
[group("submodules")]
mod build ".just/modules/build.just"
```

Use `set no-cd` in the shared configuration. Give each recipe that operates on the workspace
`[working-directory(root_dir)]`; dependencies do not inherit the caller's working directory.
Explicit file arguments are workspace-relative even when invoked from a crate. Anchor Git queries
with `git -C` and `root_dir` because expression evaluation can precede the recipe shell. Join
computed paths with `/`, for example `root_dir / "tools" / "compiler-testing-advisory.sh"`. Just
1.60.0 requires literal paths in `mod` and `import` declarations. Reserve `/` for filesystem paths.
Construct URLs with interpolated strings such as `f"{{ base }}/{{ tag }}/{{ file }}"`.

## Defaults and discovery

Bare `just` lists commands without running a workflow. Use Just's built-in module discovery so
adding a public module does not require maintaining a second list of discovery recipes:

```just
[default]
_:
    {{ just }} --list --list-submodules
```

Start every module's `Public recipes` section with a documented `[default]` recipe named `_`.
Compose it from one or more recipes in the same module. Do not use a separate default heading or
`set default-list`. For example:

```just
[default]
[doc("Display the workspace dependency graph")]
[group("deps")]
_: tree
```

Use `just --list <module>` for discovery without running the default. When adding modules, update
the root module declarations and the explicit Justfile inventory in
[format.just](../../.just/modules/format.just).

## Recipe bodies and output

Use `set quiet` and `set no-exit-message` to remove duplicate command and failure output. Keep
meaningful diagnostics. Use the [shared output functions](../../.just/lib/functions.just) to open a
banner with the operation and its target, then close it only on success. For example:

```text
╭─ Running prettier --check on 46 tracked files matching '*.md'
Checking formatting...
All matched files use Prettier code style!
╰─ ✓ DONE

╭─ Running just --check --fmt-files on 11 Justfiles
╰─ ✓ DONE
```

Give `files` a short display label independent of the executable and its arguments. Show meaningful
modes such as `cargo build --release` or `cargo fmt --check`, not toolchain dates, lock switches,
target triples, or diagnostic options. Put package names and policy categories in the target. Keep
the command and target on one line. Leave `Running` and `on` unstyled, highlight the command in bold
cyan, and show patterns, paths, and package names in blue. Include the match count for Git
pathspecs. Use the same root and pathspecs to count and select files. Pass NUL-delimited paths to
the tool and skip empty inventories. Explicit selections replace discovery; validate each file
before passing the entire selection to the tool. Send status messages to stderr, respect color
preferences, and leave a blank line after each operation. Do not add spacer lines inside the banner
or pipe tool output through a formatter to extend the border. Keep interactive input intact.
Aggregates may rely on their dependencies for progress.

## Variables and tool declarations

Declare host prerequisites with `require()` under `set lazy` and resolve managed tools through
`managed_tool()`. Both return raw paths. Quote each command once in its declaration, for example
`cargo := quote(require("cargo"))` or `deny := quote(managed_tool("cargo-deny"))`. Interpolate the
command directly and quote its arguments separately. Use raw paths for filesystem checks, version
probes, and diagnostics so shell quoting never becomes part of a filename.

Local paths under `.tools/bin/` must be computable before installation; CI requires the executable
on `PATH`. Use the same path for verification and execution. Viewing a dependency tree must not
require a policy checker. Invoke standard Unix utilities such as `wc` and `xargs` directly. Use
`just_executable()` for Justfile formatting so the formatter is the same executable that started the
recipe, even when it is not on `PATH`.

Diagnostics never install tools and may stop on the first failed dependency. Group variables by
purpose, use `env()` for environment input, and export only values child processes need. Prefer
native expressions and platform attributes over shell-based configuration. Follow
[shell conventions](shell.md) for embedded Bash.

## Parameters and arguments

Use native `[arg]` declarations with descriptive `help`, long options, and short forms for frequent
flags. Name parameters for their contents. Prefer bare `long` and `short` when Just can infer the
option names. For example, `[arg("packages", long="package", short, multiple)]` collects repeated
`--package` or `-p` values in `packages`. Use `pattern` for finite choices and `=[]` for optional
list arguments. Place variadic `*args` last. Quote user values individually at the shell boundary
with `quote()`. Use f-strings instead of `+` for string interpolation. Combine lists with `++` and
use `prepend()` or `append()` to add a prefix or suffix to each item.

Use `=[]` when omission means no selection, such as an optional package list or target override.
Give options with a concrete default that value in the signature so `just --usage` displays it. In
particular, use `message-format="human"` for Cargo and tydi diagnostics, with `short` and `json` as
alternatives.

When a switch controls recipe behavior, use `[arg("check", long, flag)]` without a parameter
default. Just supplies `"true"` when present and `[]` when omitted. The root and every module import
matching `true` and `false` variables from `config.just`, so dependencies can use `(rust true)` to
check formatting or `rust` to apply it. Put optional arguments directly in the command list, as in
`["format", check && "--check"]`.

When forwarding a switch unchanged, use `value="--locked"` with `locked=false`. Dependencies pass
arguments directly, bypassing CLI option parsing. A dependency that needs the forwarded switch must
pass `"--locked"`, not `true`.

When an optional switch can arrive as `[]` through a dependency, give the receiving parameter a
falsy default, as in `verify tool expected strict=false`. A required parameter rejects an empty
list. Omit trailing arguments when their declared defaults already express the intended behavior.
`(check names)` forwards one list; `*(check *names)` runs one dependency per name, or none when the
list is empty. Only one argument can be starred per mapped dependency.

Use truthy values with `&&` for optional arguments and `||` for meaningful fallbacks. Avoid
`if`/`else` chains, explicit empty-string comparisons, and redundant `|| ""` fallbacks. With
`set lists`, `[]` is falsy but `""` and `"false"` are both truthy one-element lists. For example,
`style()` returns an empty string with `--color never` or when stderr is redirected in automatic
mode. `split()` converts that string to `[]` without changing the color code when styling is
enabled:

```just
label_blue := split(style(["stderr", "blue"]))
label_reset := label_blue && NORMAL
```

`cargo_scope` quotes each package separately, so its result can be interpolated directly.
`cargo_scope_label` renders `[typhon-source, typhon-lexer]` for two selections and `the workspace`
for none. Rustfmt uses `--all` instead of `--workspace` for its fallback.

## Dependencies and composition

Prefer declarative dependencies to invoking Just in a shell. Use parameterized dependencies for
shared setup, `module::_` for module defaults, and `&&` after the colon for work following a recipe
body. Make execution order explicit. Do not duplicate commands already owned by another recipe. Keep
validation separate from writes and cleanup. Preserve the native tools' failure behavior.

Mirror the Rust formatting and linting workflows. `format::rust` runs `format::rustfmt` then
`format::tydi`; `lint::rust` runs `lint::clippy` then `lint::tydi`. Use `&&` to run the second
recipe only after the first succeeds. Forward the same package selection to both steps and share
`--check` for formatting or `--message-format` for linting. Pass `--locked` and `--keep-going` only
to Clippy. Keep tool-specific selections such as `--rule` on the individual tydi recipes.

Keep `check` a fast type check. Compose `verify` from formatting checks, locked workspace checks,
builds and tests (including doctests), the linters including `(lint::rust "--locked")`, and locked
policy. Do not schedule a second tydi lint run. Pass `"--no-fail-fast"` to Cargo tests, not to Just.
Leave optional reports and benchmarks out of the gate. Keep CI jobs independent of Just.

### Managed tools

Declare a separate `(tools::ensure "name")` dependency for each managed executable before the
consumer. A missing local executable expands an installation dependency. A subsequent check reads
the actual version after installation, not a cached observation from before it. For example:

```just
[doc("Install only a missing executable and require the pinned version")]
[private]
ensure tool: *(install *missing(tool)) && (verify tool version(tool) true)
```

Check runtime prerequisites separately where needed. Keep the public `install` entry point, private
`confirm` selection, and per-tool `provision` recipes distinct. Guard the confirmed dependency
before expanding it: `[confirm]` runs before its own prerequisites. Use one confirmation for
explicit install-all. Healthy consumers do not prompt. Missing tools may prompt independently; CI,
redirected runs, and dry runs never provision. A mismatch must stop the consumer and identify the
expected version and corrective command. A linter failure is not a reason to reinstall it.

Keep exact `_version` values in the tools module. To change a version, check the corresponding
native CI command, release filenames and member names for each supported platform, and the tool's
reported version format. Test a clean installation, repeated installation, strict diagnostics, and
the affected consumer. Keep TLS and package-manager integrity checks enabled. Extract only the
expected executable and verify it before replacing an existing binary.

## Custom functions and private helpers

Variables hold configuration. Functions compute values and argument lists. Document every custom
function with a short comment directly above its definition. Describe its purpose or a constraint
rather than repeating its name. Document private module recipes with `[doc]` and mark them
`[private]`. Extract helpers for shared behavior such as test argument handling, not just to shorten
recipe bodies. Keep individual tool commands visible when a helper would only forward arguments.

## Aliases

Place aliases together at the end of the file, alphabetically, with no intervening blank lines. Only
add a shortcut for frequent commands when it improves usability. Avoid multiple synonyms.

## Validation checklist

- [ ] Check section order, headings, names, indentation, and `[private]` attributes.
- [ ] Confirm that `_` comes first under `Public recipes` and invokes the intended local recipes.
- [ ] Check that custom functions have comments and recipe descriptions use `[doc]`.
- [ ] Compare `just --color never --dry-run check -p typhon-source` with `--color always`. Plain
      output must contain no escape sequences, including resets.
- [ ] Run `just` and `just --list`. Check alphabetical discovery, documentation, groups, and
      spacing.
- [ ] Inspect `just --usage build::check` and dry-run commands with and without optional arguments.
      Confirm both `just --dry-run check` and `just --dry-run check -p typhon-source` select one
      scope.
- [ ] Check invocation from a nested crate and explicit paths containing spaces. Validate new files
      explicitly, not just tracked files. Ensure an unrelated missing tool does not break discovery.
- [ ] Check `Running` and `DONE` output, missing-tool diagnostics, and nonzero failure status.
- [ ] Run `just --fmt --check` and `just format::just --check`. Check any new module or imported
      file explicitly with `just --check --fmt-files` before relying on the inventory.
