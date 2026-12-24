//! Verify routing, namespace evidence and scope isolation on small module graphs.

use std::fs;

use super::Project;

#[test]
fn checks_import_groups_and_respects_anonymous_traits() {
    let p = Project::new("");

    p.rule("imports.stdlib_imports", "use std::path::{Path, PathBuf};", 2);
    p.rule("imports.stdlib_imports", "use std::{io, path}; use std::fmt::Write as _;", 0);
    p.rule(
        "imports.attributed_imports",
        "#[cfg(test)] use a::A; use c::C; #[cfg(test)] use a::B;",
        1,
    );
    p.rule("imports.attributed_imports", "#[cfg(unix)] use a::A; #[cfg(windows)] use a::B;", 0);
    p.rule("imports.attributed_imports", "use a as _; use c::C; use b as _;", 1);
    p.rule("imports.attributed_imports", "use a::Trait as _; use c::C; use b::Trait as _;", 0);
    p.write("tydi.toml", "imports.rules.qualified_macros.settings.paths=['diagnostics::info']");
    p.rule("imports.qualified_macros", "use diagnostics::info as log; fn f(){log!();}", 1);
    p.rule(
        "imports.qualified_macros",
        "use other::info; fn f(){info!(); diagnostics::info!();}",
        0,
    );
}

#[test]
fn facade_globs_need_positive_evidence_in_the_selected_scope() {
    let p = Project::new("//! Root\npub mod api;");

    fs::create_dir(p.0.path().join("demo/src/api")).unwrap();
    p.write("demo/src/api.rs", "//! Facade\nmod leaf;\npub use leaf::*;\n");
    p.write("demo/src/api/leaf.rs", "pub struct Value;");

    let args = ["lint", "--rule", "modules.facade_exports", "demo/src/api.rs"];

    p.run(&args, 0);
    p.write("demo/src/api/leaf.rs", "pub mod internal {}\npub struct Value;");

    let report = p.json(&args, 1);

    assert_eq!(report["findings"].as_array().unwrap().len(), 1);
    assert_eq!(report["findings"][0]["path"], "demo/src/api.rs");
    assert_eq!(report["findings"][0]["line"], 3);

    p.write("demo/src/api.rs", "mod leaf; pub use leaf::internal as namespace;");
    p.run(&args, 1);
    p.write("demo/src/api.rs", "mod leaf; pub use leaf::Value;");
    p.run(&args, 0);
    p.write("demo/src/api/leaf.rs", "#[cfg(windows)] pub mod internal {}");
    p.write("demo/src/api.rs", "mod leaf; #[cfg(unix)] pub use leaf::*;");
    p.run(&args, 0);
    p.write("demo/src/api.rs", "mod leaf; pub use leaf::{self as exposed, Value};");
    p.run(&args, 1);
    p.write("demo/src/api.rs", "#[path=\"other.rs\"] mod leaf; pub use leaf::*;");
    p.write("demo/src/other.rs", "pub mod internal {}");
    p.run(&args, 1);
    p.write("demo/src/other.rs", "#[path=\"api.rs\"] mod cycle; pub use cycle::*;");
    p.run(&args, 0);
}

#[test]
fn roots_facades_and_inline_modules_have_distinct_policies() {
    let p = Project::new("");

    p.rule("modules.declarations", "mod z; mod a;", 1);
    p.rule("modules.declarations", "#[macro_use] mod z; mod a;", 0);
    p.rule("modules.routing_facade", "mod implementation; struct Domain;", 1);
    p.rule("modules.routing_facade", "mod implementation; #[proc_macro] pub fn make() {}", 0);
    p.rule("modules.library_exports", "mod child; pub use child::Thing;", 1);
    p.rule("modules.library_exports", "pub mod child; use child::Thing;", 0);
    p.write("demo/src/main.rs", "mod child; pub use child::Thing; fn main() {}");
    p.run(&["lint", "--rule", "modules.routing_facade", "demo/src/main.rs"], 0);
    p.run(&["lint", "--rule", "modules.library_exports", "demo/src/main.rs"], 0);
    fs::create_dir(p.0.path().join("demo/src/outer")).unwrap();
    p.write("demo/src/outer.rs", "mod inner;");
    p.write("demo/src/outer/inner.rs", "mod nested { mod inline {} }");
    p.run(&["lint", "--rule", "modules.nesting", "demo/src"], 0);
    p.write("demo/src/outer/inner.rs", "mod nested;");
    p.run(&["lint", "--rule", "modules.nesting", "demo/src"], 1);
}
