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
fn implementation_adjacency_allows_contiguous_ambiguous_blocks(#[from(project)] p: Project) {
    let id = "implementations.adjacency";

    p.rule(id, "trait T {} struct A; impl A {} impl T for A {} impl Display for A {}", 0);
    p.rule(id, "struct B; struct A; impl From<B> for A {} impl From<u8> for A {}", 0);
    p.rule(id, "struct A; struct B; impl Other {} impl A {}", 1);
    p.rule(id, "struct A; struct B; struct C; impl From<C> for B {} impl A {}", 1);
    p.rule(id, "struct A; struct B; impl<A> Other<A> {}", 0);
    p.rule(id, "struct A; struct B; impl T for ::A {}", 0);
    p.rule(id, "struct A; #[cfg(unix)] impl T for A {} impl A {}", 0);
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
    p.rule(order, "struct A; impl A {} impl B for A {} impl Z for A {}", 0);
    p.rule(order, "struct A; impl Z for A {} #[cfg(unix)] impl B for A {}", 0);
    p.rule(unique, "struct A; impl A {} impl A {}", 1);
    p.rule(unique, "struct A; impl T for A {} impl T for A {}", 1);
    p.rule(unique, "struct A<T>(T); impl<T> A<T> {} impl<U> A<U> {}", 1);
    p.rule(unique, "impl<T: Read> A<T> {} impl<U: Write> A<U> {}", 0);
    p.rule(unique, "impl<T> A<T, m::T> {} impl<U> A<U, m::U> {}", 0);
    p.rule(unique, "impl<T> A<T, ::T> {} impl<U> A<U, ::U> {}", 0);
    p.rule(unique, "impl<T> Trait<T> for A<T> {} impl<U> Trait<U> for A<U> {}", 1);
    p.rule(unique, "/// a\nimpl A {} /// b\nimpl A {}", 1);
    p.rule(unique, "struct A<T>(T); impl A<u8> {} impl A<u16> {}", 0);
    p.rule(unique, "struct A; #[cfg(unix)] impl A {} #[cfg(windows)] impl A {}", 0);
}

#[rstest::rstest]
fn implementation_identity_preserves_lifetime_relationships(#[from(project)] p: Project) {
    let id = "implementations.uniqueness";

    p.rule(id, "struct S<'a>(&'a str); impl<'a> S<'a> {} impl<'b> S<'b> {}", 1);
    p.rule(id, "impl<'a, T: 'a> S<'a, T> {} impl<'b, U: 'b> S<'b, U> {}", 1);
    p.rule(id, "impl<'a,'b> S<'a,'b> {} impl<'x,'y> S<'y,'x> {}", 0);
    p.rule(id, "impl<'a,'b: 'a> S<'a,'b> {} impl<'x,'y> S<'x,'y> {}", 0);
    p.rule(id, "impl<'a> S<'a,'static> {} impl<'b> S<'b,'b> {}", 0);
    p.rule(id, "impl<'a> S<'a,'_> {} impl<'b> S<'b,'b> {}", 0);
    p.rule(
        id,
        "impl<'a> S<'a> where for<'x> &'x T: A<'a> {} impl<'b> S<'b> where for<'x> &'x T: A<'x> {}",
        0,
    );
    p.rule(id, "impl<'a> S<'a, m!('a)> {} impl<'b> S<'b, m!('b)> {}", 0);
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
    p.rule(kinds, "impl A { fn run(&self) {} fn make() -> *const Self {} }", 0);
    p.rule(kinds, "struct Box<T>(T); impl A { fn run(&self) {} fn make() -> Box<Self> {} }", 0);
    p.rule("method_ordering.constructors", "impl A { fn z() -> Self {} fn a() -> Self {} }", 1);
    p.rule("method_ordering.instance_methods", "impl A { fn z(&self) {} fn a(self) {} }", 1);
    p.rule("method_ordering.associated_functions", "impl A { fn z() {} fn a() {} }", 1);

    for id in [
        "method_ordering.constructors",
        "method_ordering.instance_methods",
        "method_ordering.associated_functions",
    ] {
        p.rule(id, "impl A { fn z() -> Self {} fn b(&self) {} fn a() {} }", 0);
        p.rule(id, "impl A { fn create() -> Self {} fn new() -> Self {} fn get(&self) {} fn set(&self) {} fn a() {} fn z() {} }", 0);
    }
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
    p.write("demo/src/inner/model.rs", "//! Module\n");
    p.run(&["lint", "--rule", "modules.named_modules", "demo/src/inner/model.rs"], 0);
}
