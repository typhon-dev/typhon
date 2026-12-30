//! Static rule identifiers, ownership and policy explanations.

pub(crate) const COHESION: &str = "file_lines.long_file";
pub(crate) const CONSUMER_FEATURES: &str = "dependencies.workspace_features";
pub(crate) const DISABLE_DEFAULT_FEATURES: &str = "dependencies.enabled_default_features";
pub(crate) const DOCS: &str = "source.missing_module_docs";
pub(crate) const EXCESSIVE: &str = "file_lines.oversized_file";
pub(crate) const EXPLICIT_FEATURES: &str = "dependencies.forbidden_feature";
pub(crate) const IMPORT_GROUPS: &str = "spacing.invalid_import_gap";
pub(crate) const PARAMETERIZED_SETUP: &str = "tests.unparameterized_setup";
pub(crate) const PARSE: &str = "source.invalid_syntax";

pub(crate) const PREFER_INJECTION: &str = "fixtures.redundant_construction";
pub(crate) const REPEATED_SETUP: &str = "tests.repeated_setup";

pub(crate) const RULES: &[Rule] = &[
    Rule {
        id: PARSE,
        example: "Close the parameter list in `fn run( {}` before checking layout.",
        rationale: "A broken syntax tree cannot establish reliable formatting boundaries.",
        scope: "Rust 2024 syntax only, not type checking. This error cannot be disabled.",
        owner: None,
        minimum: None,
        message: "Correct invalid Rust before checking structure.",
    },
    Rule {
        id: DOCS,
        example: "Start a parser module with `//! Parse tokens into expressions.`",
        rationale: "A module header tells readers what the file owns.",
        scope: "Checks the initial marker after an optional UTF-8 BOM, not prose quality.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Begin the file with //! documentation describing its responsibility.",
    },
    Rule {
        id: COHESION,
        example: "At the defaults, 501 lines prompt a review; 500 do not.",
        rationale: "Long files can hide unrelated responsibilities. Review cohesion before splitting.",
        scope: "Physical lines, including comments and blanks. Only the highest enabled threshold fires.",
        owner: Some(Domain::Lint),
        minimum: Some(501),
        message: "Review whether this file has distinct responsibilities.",
    },
    Rule {
        id: EXCESSIVE,
        example: "At the defaults, 1,000 lines produce one error, not an additional warning.",
        rationale: "Oversized files make independent responsibilities difficult to navigate.",
        scope: "Physical lines, including comments and blanks. A final newline adds no extra line.",
        owner: Some(Domain::Lint),
        minimum: Some(1000),
        message: "Extract distinct responsibilities from this oversized file.",
    },
    Rule {
        id: "spacing.declaration_spacing",
        example: "struct Item;\n\nimpl Item {}",
        rationale: "Separate sibling declarations without detaching their documentation.",
        scope: "Includes bodyless functions, not fields, variants or constant runs.",
        owner: Some(Domain::Format),
        minimum: None,
        message: "Leave one blank line between sibling declarations.",
    },
    Rule {
        id: IMPORT_GROUPS,
        example: "#[cfg(test)]\n#[rustfmt::skip]\nuse {a::One, b::Two};",
        rationale: "Rustfmt can erase blank lines between imports in the same category on save.",
        scope: "Adjacent imports with matching attributes and visibility. Review guards and comments before combining imports.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Keep this import group separate from adjacent imports.",
    },
    Rule {
        id: "spacing.module_groups",
        example: "pub mod api;\n\nmod implementation;",
        rationale: "Distinguish public entry points from implementation details.",
        scope: "Adjacent external modules outside macro-order and skip barriers.",
        owner: Some(Domain::Format),
        minimum: None,
        message: "Separate distinct module declaration groups by one blank line.",
    },
    thought_group(
        "thought_groups.blank_after_assert_group",
        "Leave one blank line after a test assertion group.",
        "assert!(ready);\n\nfinish();",
    ),
    thought_group(
        "thought_groups.blank_after_binding_group",
        "Leave one blank line after a binding group.",
        "let id = read();\n\nsave(id);",
    ),
    thought_group(
        "thought_groups.blank_after_block",
        "Leave one blank line after a block statement.",
        "if ready { run(); }\n\nfinish();",
    ),
    thought_group(
        "thought_groups.blank_before_assert_group",
        "Leave one blank line before a test assertion group.",
        "prepare();\n\nassert!(ready);",
    ),
    thought_group(
        "thought_groups.blank_before_binding_group",
        "Leave one blank line before a binding group.",
        "prepare();\n\nlet id = read();",
    ),
    thought_group(
        "thought_groups.blank_before_block",
        "Leave one blank line before a block statement.",
        "prepare();\n\nif ready { run(); }",
    ),
    thought_group(
        "thought_groups.blank_before_break",
        "Leave one blank line before `break`.",
        "save();\n\nbreak;",
    ),
    thought_group(
        "thought_groups.blank_before_continue",
        "Leave one blank line before `continue`.",
        "skip();\n\ncontinue;",
    ),
    thought_group(
        "thought_groups.blank_before_return",
        "Leave one blank line before `return`.",
        "save();\n\nreturn;",
    ),
    thought_group(
        "thought_groups.blank_before_tail_expr",
        "Leave one blank line before the final value expression.",
        "save();\n\nOk(())",
    ),
    thought_group(
        "thought_groups.group_consecutive_asserts",
        "Keep consecutive test assertions together.",
        "assert!(ready);\nassert_eq!(count, 1);",
    ),
    thought_group(
        "thought_groups.group_consecutive_bindings",
        "Keep consecutive bindings together regardless of line count.",
        "let x = 1;\nlet y = 2;",
    ),
    lint(
        "modules.legacy_mod_file",
        "Use a named module file instead of mod.rs.",
        "Use parser.rs with leaves under parser/.",
    ),
    lint(
        "modules.nested_test_module",
        "Keep extracted unit-test children as leaves.",
        "Route focused leaves directly from src/tests.rs or use a sibling tests.rs leaf.",
    ),
    lint(
        "modules.ungated_test_module",
        "Gate the unit-test entry module with #[cfg(test)].",
        "Use #[cfg(test)] mod tests; in production sources.",
    ),
    lint(
        "modules.invalid_test_module_name",
        "Name extracted unit-test modules tests.",
        "#[cfg(test)] mod tests;",
    ),
    lint(
        "declarations.misgrouped_declarations",
        "Keep declaration kinds and callable roles in order.",
        "Put constants before traits and ordinary functions before tests.",
    ),
    lint(
        "declarations.misordered_group_members",
        "Order names within comparable groups and constants before associated types and methods.",
        "fn a() {} followed by fn b() {}",
    ),
    lint(
        "implementations.detached_impl",
        "Keep implementations next to their owning declaration.",
        "struct Item; followed by impl Item {}",
    ),
    lint(
        "implementations.misordered_impls",
        "Put inherent implementations first, then sort trait implementations by name.",
        "impl Item {} before impl Display for Item {}",
    ),
    lint(
        "implementations.duplicate_impl",
        "Keep equivalent implementations together in one block.",
        "Combine two inherent impl Item blocks.",
    ),
    lint(
        "method_ordering.misordered_kinds",
        "Order by role, then constructors, receiver methods and associated functions.",
        "Place from_parts() -> Self before run(&self).",
    ),
    lint(
        "method_ordering.misordered_constructors",
        "Order constructors by name.",
        "from_parts before new",
    ),
    lint(
        "method_ordering.misordered_instance_methods",
        "Order receiver methods by name.",
        "read(&self) before write(&self)",
    ),
    lint(
        "method_ordering.misordered_associated_functions",
        "Order other associated functions by name.",
        "check() before validate()",
    ),
    lint(
        "conventions.single_character_lifetime",
        "Give declared lifetimes descriptive names.",
        "Use 'input instead of 'a.",
    ),
    lint(
        "conventions.empty_vec_constructor",
        "Prefer vec![] for an empty standard vector.",
        "let values: Vec<u8> = vec![];",
    ),
    lint(
        "modules.misordered_declarations",
        "Group external modules by visibility and attributes before imports.",
        "Place pub mod api; before mod internal;.",
    ),
    lint(
        "modules.nested_facade",
        "Keep filesystem-backed children of a production facade as leaves.",
        "Put the implementation directly in the child file.",
    ),
    lint(
        "modules.implementation_in_facade",
        "Move implementation items out of library roots and routing facades.",
        "Move this declaration into an implementation leaf.",
    ),
    lint(
        "modules.member_export_at_root",
        "Expose modules rather than individual members at the library root.",
        "Use pub mod api; instead of pub use api::Item;.",
    ),
    lint(
        "modules.namespace_export_in_facade",
        "Expose members, not child namespaces, from non-root facades.",
        "Keep mod implementation; private and export its members.",
    ),
    lint(
        "imports.split_attributed_imports",
        "Group imports sharing ordered attributes and visibility by module.",
        "Combine adjacent imports from the same guarded module.",
    ),
    Rule {
        id: UNUSED_DEPS,
        example: "#[cfg(test)]\nuse typhon_macros::unused_deps;\n\n#[cfg(test)]\nunused_deps![criterion, insta];",
        rationale: "Keep target-specific dependencies distinct from anonymous trait imports.",
        scope: "Private bare crate-style imports renamed to `_`, including skipped groups. Qualified trait imports are exempt.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Use `unused_deps!` for dependency markers instead of anonymous crate imports.",
    },
    lint(
        "workspace.generic_crate_name",
        "Choose a package name describing its responsibility.",
        "Use parser instead of utils.",
    ),
    lint(
        "workspace.invalid_edition_policy",
        "Inherit Rust 2024 from the workspace.",
        "Set edition.workspace = true and workspace.package.edition = \"2024\" at the root.",
    ),
    lint(
        "workspace.disabled_test_autodiscovery",
        "Keep Cargo integration-test autodiscovery enabled.",
        "Remove autotests = false and place shared infrastructure under tests/fixtures/.",
    ),
    lint(
        "workspace.missing_lint_inheritance",
        "Inherit the workspace lint policy.",
        "Set lints.workspace = true in the member manifest.",
    ),
    lint(
        "dependencies.member_version",
        "Declare dependency versions in the workspace manifest.",
        "Move a local version into workspace.dependencies.",
    ),
    Rule {
        id: CONSUMER_FEATURES,
        example: "Move features = [\"derive\"] to the member's dependency table beside workspace = true.",
        rationale: "Shared feature requests apply to every consumer, even those that do not need them.",
        scope: "Nonempty features arrays in workspace.dependencies, not resolved Cargo features.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Move feature selections to the members that need them.",
    },
    Rule {
        id: DISABLE_DEFAULT_FEATURES,
        example: "Set default-features = false in the workspace dependency table.",
        rationale: "An empty default feature may gain dependencies in a future release.",
        scope: "Workspace dependencies known to declare a default feature, even if empty.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Set default-features = false for this workspace dependency.",
    },
    Rule {
        id: EXPLICIT_FEATURES,
        example: "Request the individual features needed by the consumer instead of a bundle.",
        rationale: "Explicit feature lists make a consumer's requirements reviewable.",
        scope: "Direct member requests and forwarding of default or configured package/feature pairs.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Request individual dependency features instead of this aggregate feature.",
    },
    lint(
        "dependencies.invalid_workspace_inheritance",
        "Inherit the shared dependency and default-feature policy.",
        "Use workspace = true with consumer-specific features.",
    ),
    lint(
        "dependencies.binary_dependency_in_library",
        "Keep this dependency out of packages providing libraries.",
        "[lint.dependencies.binary_dependency_in_library]\nenabled = true\nsettings.packages = [\"anyhow\"]",
    ),
    lint(
        "dependencies.tool_boundary_violation",
        "Keep tools isolated from compiler crates and shared leaves dependency-free.",
        "[lint.dependencies.tool_boundary_violation]\nenabled = true\n\n[lint.dependencies.tool_boundary_violation.settings]\npackages = [\"tydi\"]\nshared_leaves = [\"typhon-macros\"]",
    ),
    lint(
        "tests.unqualified_attribute",
        "Qualify the framework attribute through its defining crate.",
        "Use #[rstest::fixture] rather than an imported alias.",
    ),
    lint(
        "tests.missing_case_description",
        "Give each rstest case a description.",
        "Use #[case::empty_input(\"\")] instead of #[case(\"\")].",
    ),
    lint(
        "tests.generic_case_description",
        "Describe the behavior or boundary instead of using a generic case label.",
        "Use #[case::empty_input(\"\")] instead of #[case::test_1(\"\")].",
    ),
    lint(
        "tests.standalone_helper",
        "Replace the standalone test helper with a fixture or a method on its owning type.",
        "Use an injected provider for setup and a fixture method for repeated assertions.",
    ),
    lint(
        "fixtures.duplicate_provider",
        "Parameterize the existing provider for this type.",
        "Use #[with(...)] to select different setup scenarios.",
    ),
    lint(
        "fixtures.missing_struct_suffix",
        "End the dedicated fixture struct name with Fixture.",
        "Return TokensFixture from tokens.",
    ),
    lint(
        "fixtures.noncanonical_provider_name",
        "Use the snake case name of the underlying fixture type.",
        "Name a provider of Arc<AstNode> ast_node.",
    ),
    lint(
        "fixtures.unnamed_return_type",
        "Return a named type rather than an anonymous shape or collection.",
        "Wrap Vec<Token> in a TokensFixture struct.",
    ),
    lint(
        "fixtures.unintended_test_target",
        "Cargo discovers tests/fixtures.rs as an integration test.",
        "Move the shared entry point to tests/fixtures/support.rs and update module paths.",
    ),
    lint(
        "fixtures.misplaced_provider",
        "Define providers in the owning fixture scope, not in a routing facade.",
        "Place a unit provider in src/fixtures.rs or a fixtures leaf.",
    ),
    lint(
        "fixtures.redundant_fixture_term",
        "Name the injected value without the word fixture.",
        "Use database for a DatabaseFixture value.",
    ),
    lint(
        "fixtures.direct_call",
        "Inject the fixture rather than calling its provider directly.",
        "Accept the provided value as a test parameter.",
    ),
    lint(
        "fixtures.ambiguous_call",
        "Check whether this call resolves to a fixture provider.",
        "Review conditional or reassigned bindings before refactoring.",
    ),
    lint(
        "fixtures.test_double_provider_name",
        "Name the fixture provider after the value it supplies.",
        "Use service instead of mock_service.",
    ),
    lint(
        "tests.test_double_binding_name",
        "Name the binding after its role rather than its test-double implementation.",
        "Use input instead of dummy_input.",
    ),
    lint(
        "tests.test_double_documentation",
        "Describe the test input or provider without test-double terminology.",
        "Use 'an in-memory store' instead of 'a fake store'.",
    ),
    lint(
        "tests.test_double_function_name",
        "Name the test after the behavior it verifies without test-double terminology.",
        "Use rejects_empty_input instead of rejects_dummy_input.",
    ),
    lint(
        "tests.unparameterized_cases",
        "Consider named cases for repeated test behavior.",
        "Replace varying literal inputs with named cases after review.",
    ),
    Rule {
        id: PREFER_INJECTION,
        example: "Inject #[with(\"input\")] project: Project instead of constructing the same project manually.",
        rationale: "An accessible fixture already provides this setup.",
        scope: "Direct constructor wrappers with matching inputs in tests and composed fixtures.",
        owner: Some(Domain::Lint),
        minimum: None,
        message: "Consider injecting the existing fixture instead of constructing this input.",
    },
    Rule {
        id: REPEATED_SETUP,
        example: "Provide the ready-to-use input without moving test actions.",
        rationale: "Repeated setup can be maintained in one fixture.",
        scope: "One or two identical leading call bindings in related tests. Set settings.minimum to at least two.",
        owner: Some(Domain::Lint),
        minimum: Some(3),
        message: "Consider injecting the common setup shared by these tests.",
    },
    Rule {
        id: PARAMETERIZED_SETUP,
        example: "Use #[with(value)] to vary an injected fixture's input.",
        rationale: "A single parameterized fixture can supply multiple setup variants.",
        scope: "Leading call bindings that differ in literal inputs or local names. Set settings.minimum to at least two.",
        owner: Some(Domain::Lint),
        minimum: Some(3),
        message: "Consider a parameterized fixture for this setup and pass inputs with `#[with(...)]`.",
    },
];

pub(crate) const UNUSED_DEPS: &str = "imports.anonymous_dependency_import";

/// A request selects exactly one family of rules. Parser integrity is shared.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Domain {
    /// Whitespace and layout only.
    Format,
    /// Non-formatting source policy only.
    #[default]
    Lint,
}

impl Domain {
    pub(crate) const fn command(self) -> &'static str {
        match self {
            Self::Format => "tydi fmt --check",
            Self::Lint => "tydi lint",
        }
    }

    pub(crate) const fn namespace(self) -> &'static str {
        match self {
            Self::Format => "fmt",
            Self::Lint => "lint",
        }
    }
}

/// A single configurable constraint. The ID also supplies the configuration namespace.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Rule {
    pub(crate) example: &'static str,
    pub(crate) id: &'static str,
    pub(crate) message: &'static str,
    pub(crate) minimum: Option<usize>,
    pub(crate) owner: Option<Domain>,
    pub(crate) rationale: &'static str,
    pub(crate) scope: &'static str,
}

impl Rule {
    pub(crate) fn correctable(&self) -> bool {
        matches!(self.id, "spacing.declaration_spacing" | "spacing.module_groups")
            || self.id.starts_with("thought_groups.")
    }
}

pub(crate) fn help(id: &str) -> Option<&'static str> {
    if id == PREFER_INJECTION {
        return Some(
            "Inject the fixture as a parameter. Use `#[with(...)]` for inputs and `#[from(...)]` for a different binding name.",
        );
    }

    if id == UNUSED_DEPS {
        return Some(
            "Import with `use typhon_macros::unused_deps;` and list dependencies used by other targets in `unused_deps![...]`. Preserve conditional guards.",
        );
    }

    matches!(id, IMPORT_GROUPS | "imports.split_attributed_imports").then_some(
        "Consider a single `use { ... };` block with `#[rustfmt::skip]` to keep these imports together on save. Preserve visibility, guards and comments.",
    )
}

const fn lint(id: &'static str, message: &'static str, example: &'static str) -> Rule {
    Rule {
        id,
        message,
        example,
        minimum: None,
        owner: Some(Domain::Lint),
        rationale: "Keep related definitions easy to locate and their intent explicit.",
        scope: "Authored declarations with sufficient syntax evidence. No automatic rewrites.",
    }
}

pub(crate) fn message(id: &str) -> &'static str {
    RULES.iter().find(|rule| rule.id == id).expect("registered rule").message
}

const fn thought_group(id: &'static str, message: &'static str, example: &'static str) -> Rule {
    Rule {
        id,
        example,
        message,
        minimum: None,
        owner: Some(Domain::Format),
        rationale: "Keep related statements together and separate them from the next operation.",
        scope: "Between statements, never at block edges. Comments interrupt runs. Assertion groups require a #[test] function.",
    }
}
