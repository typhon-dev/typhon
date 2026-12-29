# tydi

Follow the [workspace instructions](../../AGENTS.md) and read the [tool overview](README.md).

- Keep the CLI responsible for invocation and rendering. Rules inspect immutable inputs, share
  parsed syntax and return findings; keep filesystem writes and compiler-crate dependencies out.
- Assign each rule to `lint` or `fmt`. Test that it never runs under the other command. Syntax
  integrity is a shared prerequisite, not a reason to mix lint and formatter findings.
- Use `category.rule` in lower snake case. Group by responsibility. Name lints for the detected
  violation (`tests.unqualified_attribute`) and format rules for the desired layout
  (`thought_groups.blank_before_return`). Keep remediation and severity out of the ID.
- Treat unknown resolution as inconclusive, not a confirmed violation. Preserve original byte
  ranges, comments, attributes, opaque macro tokens and skipped regions. A preview never authorizes
  an edit.
- Add positive, negative and configuration cases for each rule. Verify diagnostic ID, range,
  severity, exit code and unchanged bytes. Compare JSON across worker counts when changing traversal
  or merging.
- Run package-scoped locked checks, tests, strict Clippy and pinned formatting through Just.
  Exercise the release binary on `--package tydi` before reporting wider Typhon findings. Keep
  workspace debt out of focused tool changes.
