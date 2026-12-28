# typhon-macros

Dependency-free declarative macros shared by Typhon compiler crates and developer tools. Macros that
describe a particular stage, such as the AST node inventory, stay with that stage.

The pinned Cargo checks dependency usage across targets, so another target's use is normally enough.
If a target needs an explicit marker, `unused_deps!` names the dependencies without suppressing the
entire lint. For example, a library's test build can acknowledge a benchmark-only dependency:

```rust
#[cfg(test)]
use typhon_macros::unused_deps;

#[cfg(test)]
unused_deps![criterion];
```

Each name expands to an anonymous crate import. Use the local Rust name, including any Cargo rename.
Remove dependencies unused across the entire package rather than listing them here. Keep trait
imports such as `use std::io::Write as _;` explicit.
