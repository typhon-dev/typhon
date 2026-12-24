//! Static rule identifiers, ownership and policy explanations.

pub(crate) const COHESION: &str = "file_lines.cohesion";
pub(crate) const DOCS: &str = "source.module_docs";
pub(crate) const EXCESSIVE: &str = "file_lines.excessive";
pub(crate) const PARSE: &str = "source.parse";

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
        id: "spacing.import_groups",
        example: "#[cfg(test)] use a::A;\n#[cfg(test)] use b::B;\n\nuse c::C;",
        rationale: "Make the extent of a shared import guard visible.",
        scope: "Adjacent attributed imports and bare dependency markers, without movement.",
        owner: Some(Domain::Format),
        minimum: None,
        message: "Separate grouped imports from adjacent imports by one blank line.",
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
        "thought_groups.blank_after_multiline_let",
        "Leave one blank line after a multiline binding.",
        "let id = input\n    .read();\n\nsave(id);",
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
        "thought_groups.blank_before_multiline_let",
        "Leave one blank line before a multiline binding.",
        "prepare();\n\nlet id = input\n    .read();",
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
        "Keep consecutive single-line bindings together.",
        "let x = 1;\nlet y = 2;",
    ),
    lint(
        "modules.named_modules",
        "Use a named module file instead of mod.rs.",
        "Use parser.rs with leaves under parser/.",
    ),
    lint(
        "modules.test_module_name",
        "Name extracted unit-test modules tests.",
        "#[cfg(test)] mod tests;",
    ),
    lint(
        "declarations.grouping",
        "Keep declaration kinds and callable roles in order.",
        "Put constants before traits and ordinary functions before tests.",
    ),
    lint(
        "declarations.group_ordering",
        "Order names within comparable groups and constants before associated types and methods.",
        "fn a() {} followed by fn b() {}",
    ),
    lint(
        "implementations.adjacency",
        "Keep implementations next to their owning declaration.",
        "struct Item; followed by impl Item {}",
    ),
    lint(
        "implementations.ordering",
        "Put inherent implementations first, then sort trait implementations by name.",
        "impl Item {} before impl Display for Item {}",
    ),
    lint(
        "implementations.uniqueness",
        "Keep equivalent implementations together in one block.",
        "Combine two inherent impl Item blocks.",
    ),
    lint(
        "method_ordering.kind_order",
        "Order by role, then constructors, receiver methods and associated functions.",
        "Place from_parts() -> Self before run(&self).",
    ),
    lint("method_ordering.constructors", "Order constructors by name.", "from_parts before new"),
    lint(
        "method_ordering.instance_methods",
        "Order receiver methods by name.",
        "read(&self) before write(&self)",
    ),
    lint(
        "method_ordering.associated_functions",
        "Order other associated functions by name.",
        "check() before validate()",
    ),
    lint(
        "conventions.lifetime_name",
        "Give declared lifetimes descriptive names.",
        "Use 'input instead of 'a.",
    ),
    lint(
        "conventions.vector_construction",
        "Prefer vec![] for an empty standard vector.",
        "let values: Vec<u8> = vec![];",
    ),
    lint(
        "modules.declarations",
        "Group external modules by visibility and attributes before imports.",
        "Place pub mod api; before mod internal;.",
    ),
    lint(
        "modules.nesting",
        "Keep filesystem-backed children of a production facade as leaves.",
        "Put the implementation directly in the child file.",
    ),
    lint(
        "modules.routing_facade",
        "Keep routing facades free of domain logic.",
        "Move this declaration into an implementation leaf.",
    ),
    lint(
        "modules.library_exports",
        "Expose modules rather than individual members at the library root.",
        "Use pub mod api; instead of pub use api::Item;.",
    ),
    lint(
        "modules.facade_exports",
        "Expose members, not child namespaces, from non-root facades.",
        "Keep mod implementation; private and export its members.",
    ),
    lint(
        "imports.attributed_imports",
        "Group imports sharing ordered attributes and visibility by module.",
        "Combine adjacent imports from the same guarded module.",
    ),
    lint(
        "imports.stdlib_imports",
        "Import standard-library modules and qualify named members.",
        "Use std::path and refer to path::Path.",
    ),
    lint(
        "imports.qualified_macros",
        "Use designated macros through their defining crate.",
        "Configure settings.paths and invoke diagnostics::info! directly.",
    ),
    lint(
        "workspace.crate_name",
        "Choose a package name describing its responsibility.",
        "Use parser instead of utils.",
    ),
    lint(
        "workspace.workspace_lints",
        "Inherit the workspace lint policy.",
        "Set lints.workspace = true in the member manifest.",
    ),
    lint(
        "dependencies.centralized_versions",
        "Declare dependency versions in the workspace manifest.",
        "Move a local version into workspace.dependencies.",
    ),
    lint(
        "dependencies.inherit_workspace",
        "Inherit the shared dependency and default-feature policy.",
        "Use workspace = true with consumer-specific features.",
    ),
    lint(
        "dependencies.binary_only",
        "Keep this dependency out of packages providing libraries.",
        "Configure settings.packages with binary-only dependencies.",
    ),
    lint(
        "dependencies.direction",
        "Remove the prohibited dependency edge.",
        "Configure settings.forbidden with pairs of consumer and provider names.",
    ),
    lint(
        "dependencies.tool_dependency",
        "Application packages must not depend on developer tools.",
        "List tool packages in settings.packages.",
    ),
    lint(
        "features.optional_dependency_gate",
        "Gate this optional dependency with the feature named for its local alias.",
        "Use export = [\"dep:export\"] in the features table.",
    ),
    lint(
        "features.forwarding",
        "Forward this feature to the next dependency in the configured chain.",
        "List ordered package/feature names in settings.chains.",
    ),
    lint(
        "attributes.qualified_attributes",
        "Qualify the framework attribute through its defining crate.",
        "Use #[rstest::fixture] rather than an imported alias.",
    ),
    lint(
        "attributes.case_description",
        "Give each parameterized case a name.",
        "Use #[case::empty_input(\"\")] instead of #[case(\"\")].",
    ),
    lint(
        "fixtures.location",
        "Define providers in the owning fixture scope, not in a routing facade.",
        "Place a unit provider in src/fixtures.rs or a fixtures leaf.",
    ),
    lint(
        "fixtures.naming",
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
        "fixtures.terminology",
        "Prefer fixture terminology in test identifiers and documentation.",
        "Use service_fixture rather than mock_service for a test helper.",
    ),
    lint(
        "tests.parameterized_cases",
        "Consider named cases for repeated test behavior.",
        "Replace varying literal inputs with named cases after review.",
    ),
    lint(
        "tests.repeated_setup",
        "Consider injecting the common setup shared by these tests.",
        "Provide the ready-to-use input without moving test actions.",
    ),
];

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
