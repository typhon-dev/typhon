# Shell Conventions

This document outlines shell scripting conventions for the Typhon project.

Use it for standalone shell scripts and shell embedded in GitHub workflows, Makefiles, Dockerfiles,
heredocs, or other configuration files.

## Project Configuration

Shell formatting inherits from [`.editorconfig`](../../.editorconfig):

- UTF-8 files
- LF line endings
- Final newline for most file types
- Two-space default indentation
- Shell-specific settings enable padding preservation, spaced redirects, and switch-case indentation

No repository-wide ShellCheck configuration is currently tracked. New shell automation should be
written so it passes ShellCheck unless a documented project constraint requires an exception.

## Interpreter Choice

Use Bash when a script needs arrays, `[[ ... ]]`, `local`, process substitution, or `pipefail`. Use
POSIX `sh` only when portability to minimal shells is required.

Standalone Bash scripts should start with:

```bash
#!/usr/bin/env bash

set -euo pipefail
```

Standalone POSIX shell scripts should start with:

```sh
#!/usr/bin/env sh

set -eu
```

Always use the `env` shebang form for portability across macOS, Linux, and development environments.

## Strict Mode

The default Bash strict mode is:

```bash
set -euo pipefail
```

This means:

- `-e` exits on unhandled command failures
- `-u` treats unset variables as errors
- `pipefail` fails a pipeline when any command in the pipeline fails

For POSIX `sh`, use `set -eu` unless the target shell is known to support `pipefail`.

Use tightly scoped exceptions when a nonzero status is expected:

```bash
set -euo pipefail

matches=$(grep -c "warning" build.log || true)
printf 'warnings: %s\n' "$matches"
```

## Quoting and Variables

- Quote variable expansions in command arguments
- Prefer lowercase local variable names
- Reserve uppercase names for exported environment variables and externally supplied settings
- Use `${name}` when adjacent characters would make `$name` ambiguous
- Prefer `printf` over `echo` when output contains escapes, starts with `-`, or needs exact newline
  handling
- Use `echo` for simple known messages and single-line exports without those concerns, including
  `NAME=value` writes to `$GITHUB_ENV` or `$GITHUB_OUTPUT`

## Embedded Shell

Different hosts run shell differently:

- GitHub Actions with `shell: bash` enables `errexit` and `pipefail`; add `set -u` or use an
  explicit `bash -euo pipefail` shell when strict nounset behavior matters
- Makefile recipes run each line in a fresh shell unless `.ONESHELL` or explicit shell flags change
  that behavior
- Dockerfile `RUN` defaults to `/bin/sh -c`; use a `SHELL` directive when a stage requires Bash

When embedding multi-line shell, make the host behavior explicit instead of relying on defaults.
Separate logical sections with blank lines, including in workflow `run` scripts. Keep related
commands together rather than inserting a blank line between every command.

## Cleanup

Use `trap` for temporary files, directories, background processes, and other resources that need
cleanup on success or failure:

```bash
#!/usr/bin/env bash
set -euo pipefail

workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT

cp input.ty "${workdir}/input.ty"
printf 'workspace: %s\n' "$workdir"
```

Use single quotes around trap handlers so variables expand when the trap runs, not when it is
registered.

## Destructive Commands

For destructive operations:

- Prefer preview or dry-run modes
- Require explicit confirmation or a clearly named force flag
- Print the target path or branch before deleting anything
- Avoid `rm -rf` on interpolated paths unless the path is validated and quoted
- Prefer purpose-built commands such as `find ... -delete` when they are safer and clearer

## Validation

When the tools are available, validate changed scripts with:

```shell
shellcheck path/to/script.sh
shfmt --diff path/to/script.sh
```

Review formatter diffs before applying them with write mode.
