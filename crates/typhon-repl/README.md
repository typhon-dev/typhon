# typhon-repl

Interactive REPL (Read-Eval-Print Loop) for the Typhon programming language.

Run `just repl` from the workspace root to start the shell. It reads lines, maintains history in
`typhon_history.txt`, and exits on `exit` or `quit`. Other input produces a message rather than
executing code.

## Library API

Use `typhon_repl::repl::run(verbose)` to start the interactive shell. It returns
`Result<(), rustyline::error::ReadlineError>` for editor initialization and history-entry failures,
without wrapping those errors. History loading and saving failures remain terminal messages rather
than returned errors. Evaluation and initial-file loading are not implemented.
