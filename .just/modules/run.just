import "../lib/config.just"

# ---------------------------------------------------------------------------
# Public recipes
# ---------------------------------------------------------------------------

[default]
[doc("Display Typhon CLI help")]
[group("run")]
_: help

[arg("args", help="Forward arguments to the Typhon CLI")]
[doc("Run the Typhon CLI with the supplied arguments")]
[group("run")]
[working-directory(root_dir)]
cli *args:
    {{ info(banner("the CLI", "Typhon")) }}

    {{ cargo }} run --package typhon -- {{ quote(args) }}

    {{ info(done_msg()) }}

[arg("args", help="Forward arguments to tyc")]
[doc("Run the single-file Typhon compiler")]
[group("run")]
[working-directory(root_dir)]
compiler *args:
    {{ info(banner("the compiler", "tyc")) }}

    {{ cargo }} run --package typhon-compiler --bin tyc -- {{ quote(args) }}

    {{ info(done_msg()) }}

[doc("Display Typhon CLI help")]
[group("run")]
help: (cli "--help")

[arg("path", help="Select a workspace source file instead of the embedded sample")]
[doc("Inspect the parsed AST without executing the program")]
[group("run")]
[working-directory(root_dir)]
parse path=[]:
    {{ info(banner("the parser", path && colored_args(path) || "the embedded sample")) }}

    {{ cargo }} run --package typhon-parser --example parse_module -- {{ quote(path) }}

    {{ info(done_msg()) }}

[doc("Launch the Typhon REPL")]
[group("run")]
[working-directory(root_dir)]
repl:
    {{ info(banner("the REPL", "Typhon")) }}

    {{ cargo }} run --package typhon

    {{ info(done_msg()) }}
