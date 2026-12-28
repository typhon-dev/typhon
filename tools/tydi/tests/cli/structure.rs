//! Compare local declarations only when their role, owner and identity are known.

use std::fs;

use super::Project;
use super::workspaces::project;

#[rstest::rstest]
fn declaration_groups_and_comparisons_are_independent(#[from(project)] p: Project) {
    let order = "declarations.group_ordering";
    let group = "declarations.grouping";

    p.rule(group, "fn z() {} struct S;", 1);
    p.rule(group, "#[test] fn a() {} fn z() {}", 1);
    p.rule(group, "#[rstest::fixture] #[test] fn f() {}", 1);
    p.rule(group, "#[cfg_attr(test, test)] fn f() {} fn g() {}", 0);
    p.rule(group, "#[tokio::test] async fn a() {} fn b() {}", 1);
    p.rule(order, "#[cfg(unix)] fn z() {} #[cfg(unix)] fn a() {}", 1);
    p.rule(order, "#[cfg(unix)] fn z() {} #[cfg(windows)] fn a() {}", 0);
    p.rule(order, "const Z:u8=0; static A:u8=1;", 1);
    p.rule(order, "struct C; impl C {} struct a;", 1);
    p.rule(order, "trait T { fn f(); type A; }", 1);
    p.rule(order, "fn z() {} #[test] fn a() {}", 0);
    p.rule(order, "fn a() {} fn A() {}", 0);
    p.write("tydi.toml", "lint.declarations.group_ordering.settings.case_sensitive=true");
    p.rule(order, "fn a() {} fn A() {}", 1);
    p.write("tydi.toml", "lint.declarations.group_ordering.settings.alphabetical=false");
    p.rule(order, "fn z() {} fn a() {}", 0);
    p.rule(group, "fn z() {} struct S;", 1);
    p.write("tydi.toml", "lint.source.module_docs.settings.alphabetical=true");
    p.run(&["config", "validate"], 2);
}

#[rstest::rstest]
fn implementation_clusters_require_unique_evidence(#[from(project)] p: Project) {
    let unique = "implementations.uniqueness";
    let adjacent = "implementations.adjacency";
    let order = "implementations.ordering";

    p.rule(adjacent, "struct A; struct B; impl A {}", 1);
    p.rule(adjacent, "trait T {} struct B; impl T for External {}", 1);
    p.rule(adjacent, "struct A; struct B; impl Foreign<A> for External {}", 1);
    p.rule(adjacent, "trait T {} struct B; impl T for B {}", 0);
    p.rule(order, "struct A; impl Z for A {} impl A {}", 1);
    p.rule(order, "struct A; impl Z for A {} impl B for A {}", 1);
    p.rule(unique, "struct A; impl A {} impl A {}", 1);
    p.rule(unique, "struct A; impl T for A {} impl T for A {}", 1);
    p.rule(unique, "struct A<T>(T); impl<T> A<T> {} impl<U> A<U> {}", 1);
    p.rule(unique, "impl<T: Read> A<T> {} impl<U: Write> A<U> {}", 0);
    p.rule(unique, "impl<T> A<T, m::T> {} impl<U> A<U, m::U> {}", 0);
    p.rule(unique, "impl<T> Trait<T> for A<T> {} impl<U> Trait<U> for A<U> {}", 1);
    p.rule(unique, "/// a\nimpl A {} /// b\nimpl A {}", 1);
    p.rule(unique, "struct A<T>(T); impl A<u8> {} impl A<u16> {}", 0);
    p.rule(unique, "struct A; #[cfg(unix)] impl A {} #[cfg(windows)] impl A {}", 0);
}

#[rstest::rstest]
fn method_kinds_use_return_shapes_not_names(#[from(project)] p: Project) {
    let kinds = "method_ordering.kind_order";

    p.rule(kinds, "impl A { fn run(&self) {} fn make() -> Self {} }", 1);
    p.rule(
        kinds,
        "use std::pin::Pin; impl A { fn run(&self) {} fn make() -> Pin<Box<Self>> {} }",
        1,
    );
    p.rule(kinds, "use std::sync::Arc; impl A { fn run(&self) {} fn make() -> Arc<Self> {} }", 1);
    p.rule(kinds, "impl A { fn run(&self) {} fn make() -> Result<Box<Self>, E> {} }", 1);
    p.rule(kinds, "impl A { fn run(&self) {} fn new() -> Vec<Self> {} }", 0);
    p.rule(kinds, "impl A { fn run(&self) {} fn make() -> &'static Self {} }", 0);
    p.rule(kinds, "struct Box<T>(T); impl A { fn run(&self) {} fn make() -> Box<Self> {} }", 0);
    p.rule("method_ordering.constructors", "impl A { fn z() -> Self {} fn a() -> Self {} }", 1);
    p.rule("method_ordering.instance_methods", "impl A { fn z(&self) {} fn a(self) {} }", 1);
    p.rule("method_ordering.associated_functions", "impl A { fn z() {} fn a() {} }", 1);
}

#[rstest::rstest]
fn naming_and_construction_check_declarations_not_spelling_alone(#[from(project)] p: Project) {
    let vector = "conventions.vector_construction";
    let lifetime = "conventions.lifetime_name";

    p.rule(lifetime, "fn f<'a>(s: &'a str) {}", 1);
    p.rule(lifetime, "fn f<'input>(x: &'input str, y: &'static str, z: &'_ str) {}", 0);
    p.rule(vector, "fn f() { Vec::<u8>::new(); std::vec::Vec::new(); }", 2);
    p.rule(vector, "struct Vec; fn f() { Vec::new(); }", 0);
    p.rule(vector, "use other::Vec; fn f() { Vec::new(); }", 0);
    p.rule(vector, "fn f<Vec>() { Vec::new(); }", 0);
    p.rule(vector, "fn f() { vec![]; Vec::with_capacity(0); }", 0);
    p.rule("modules.test_module_name", "#[cfg(test)] mod parser_tests;", 1);
    p.rule("modules.test_module_name", "mod parser_tests {}", 0);
    fs::create_dir_all(p.0.path().join("demo/src/inner")).unwrap();
    p.write("demo/src/inner/mod.rs", "//! Module\n");
    p.run(&["lint", "--rule", "modules.named_modules", "demo/src"], 1);
}
