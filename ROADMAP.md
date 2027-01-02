# Project Roadmap

This inventory covers the full language, compiler, runtime, standard library, tools, documentation,
and verification scope. It records feature state rather than delivery order or an execution plan.

## Status and Evidence

| Status         | Meaning                                                                                                                          |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| 🟢 Complete    | The stated bounded feature is implemented or its design is specified; integration and validation limits are recorded separately. |
| 🟡 In Progress | Drafts, scaffolding, partial implementations, or unfinished integration exist; notes identify the supported scope.               |
| ⚪ Not Started | The capability has no substantive implementation; declarations or protocol wiring alone do not establish it.                     |

Status notes cite tracked source, specifications, and authored tests. Test and benchmark presence is
separate from passing results, conformance, native execution, or measured performance. No current
workspace-wide passing gate is asserted by these labels. Design documentation and implementation
status are distinct: syntax or a node type can exist without native support for the construct.

## Language Design & Specification

| Feature                                                                                                               | Status         |
| --------------------------------------------------------------------------------------------------------------------- | -------------- |
| [Complete syntax specification compatible with Python 3.8+](#complete-syntax-specification-compatible-with-python-38) | 🟡 In Progress |
| [Type system design](#type-system-design)                                                                             | 🟡 In Progress |
| [Formal semantics documentation](#formal-semantics-documentation)                                                     | 🟡 In Progress |
| [Memory model specification](#memory-model-specification)                                                             | 🟡 In Progress |

The [grammar](docs/language/GRAMMAR.md) and [specification](docs/language/SPECIFICATION.md) contain
syntax and design descriptions. Full Python compatibility, formal semantics, and a complete
memory-safety contract are not established by those descriptions.

## Complete syntax specification compatible with Python 3.8+

| Feature                                      | Status      |
| -------------------------------------------- | ----------- |
| Define grammar rules for expressions         | 🟢 Complete |
| Define grammar rules for statements          | 🟢 Complete |
| Define grammar rules for modules and imports | 🟢 Complete |
| Document syntax differences from Python      | 🟢 Complete |

The completed items here refer to written grammar rules and descriptions, not a Python conformance
result. The [grammar](docs/language/GRAMMAR.md) describes the intended surface syntax; parser and
backend coverage must be assessed separately.

## Type system design

| Feature                                       | Status         |
| --------------------------------------------- | -------------- |
| Primitive types (int, float, bool, str, etc.) | 🟢 Complete    |
| Compound types (lists, tuples, dicts, etc.)   | 🟢 Complete    |
| Function types and signatures                 | 🟡 In Progress |
| Generic types                                 | 🟡 In Progress |
| Gradual typing support                        | ⚪ Not Started |
| Type aliases and custom types                 | 🟡 In Progress |

Draft descriptions already exist for
[function types](docs/language/SPECIFICATION.md#33-function-types),
[generics](docs/language/SPECIFICATION.md#36-generics), and
[type aliases](docs/language/SPECIFICATION.md#39-type-aliases). These are design evidence, not a
claim that general generic instantiation or all custom-type behavior is implemented. Gradual typing
needs an explicit design contract; permissive `Any` fallbacks are not that contract.

## Formal semantics documentation

| Feature                           | Status         |
| --------------------------------- | -------------- |
| Execution model                   | ⚪ Not Started |
| Scoping rules                     | ⚪ Not Started |
| Name binding rules                | ⚪ Not Started |
| Type checking and inference rules | 🟡 In Progress |
| Operator semantics                | 🟡 In Progress |

The specification contains [type-system prose](docs/language/SPECIFICATION.md#3-type-system) and
[semantic rules](docs/language/SPECIFICATION.md#5-semantic-rules). These are partial narrative
descriptions, not a complete formalization; the formal type-semantics appendix remains an outline.

## Memory model specification

| Feature                      | Status         |
| ---------------------------- | -------------- |
| Value ownership rules        | 🟡 In Progress |
| Reference semantics          | 🟡 In Progress |
| Lifetime management approach | 🟡 In Progress |
| Memory safety guarantees     | ⚪ Not Started |

The [memory-management description](docs/language/SPECIFICATION.md#56-memory-management) outlines
reference counting, cycle detection, escape analysis, and ownership-related optimization. Detailed
ownership, lifetime, and safety contracts remain incomplete. This design status is separate from the
[runtime implementation](#memory-management-implementation).

## Compiler Implementation

| Feature                                              | Status         |
| ---------------------------------------------------- | -------------- |
| [Frontend](#frontend)                                | 🟡 In Progress |
| [Middle-end](#middle-end)                            | 🟡 In Progress |
| [Backend](#backend)                                  | 🟡 In Progress |
| Reusable compilation coordinator (`typhon-compiler`) | 🟡 In Progress |

The [compiler library](crates/typhon-compiler/README.md) coordinates single-module requests through
semantic analysis, MIR, LLVM IR or a native object. `typhon check`, `typhon build` and `tyc` share
the frontend and diagnostic renderer. The binaries choose input and output paths and control
terminal output. The backend links native objects.

## Frontend

| Feature                                                                       | Status         |
| ----------------------------------------------------------------------------- | -------------- |
| [Lexer implementation](#lexer-implementation)                                 | 🟢 Complete    |
| [Parser implementation](#parser-implementation)                               | 🟡 In Progress |
| [Name resolution and binding analysis](#name-resolution-and-binding-analysis) | 🟡 In Progress |
| [Type checking system](#type-checking-system)                                 | 🟡 In Progress |

### Lexer implementation

| Feature                             | Status      |
| ----------------------------------- | ----------- |
| Token definitions                   | 🟢 Complete |
| Handling whitespace and indentation | 🟢 Complete |
| Source location tracking            | 🟢 Complete |
| Error reporting                     | 🟢 Complete |

The [lexer](crates/typhon-lexer/src/lexer.rs) and [focused tests](crates/typhon-lexer/tests/)
implement these components. Component-level completion does not certify compatibility with every
Python lexical construct.

### Parser implementation

| Feature              | Status         |
| -------------------- | -------------- |
| AST node definitions | 🟢 Complete    |
| Expression parsing   | 🟢 Complete    |
| Statement parsing    | 🟢 Complete    |
| Module parsing       | 🟢 Complete    |
| Error recovery       | 🟡 In Progress |

AST definitions and parsing implementations cover the authored syntax families; the component labels
do not establish full Python syntax conformance.
[Recovery helpers](crates/typhon-parser/src/parser/core.rs) exist, but the
[module parser](crates/typhon-parser/src/modules/module.rs) propagates parse errors directly.
Integrated recovery is therefore incomplete.

### Name resolution and binding analysis

| Feature                     | Status         |
| --------------------------- | -------------- |
| Symbol table implementation | 🟢 Complete    |
| Scope handling              | 🟢 Complete    |
| Closure analysis            | 🟢 Complete    |
| Import resolution           | ⚪ Not Started |
| Forward references          | ⚪ Not Started |

### Type checking system

| Feature                                | Status         |
| -------------------------------------- | -------------- |
| Type compatibility rules               | 🟡 In Progress |
| Type inference engine                  | 🟡 In Progress |
| Constraint-based solving               | 🟡 In Progress |
| Semantic validation                    | 🟡 In Progress |
| Control flow analysis (CFG)            | 🟢 Complete    |
| Definite assignment analysis           | 🟢 Complete    |
| Dead code detection                    | 🟢 Complete    |
| Method lookup (hardcoded built-ins)    | 🟢 Complete    |
| Method lookup (metadata-driven system) | ⚪ Not Started |
| Subtyping relationships                | 🟡 In Progress |
| Type narrowing                         | 🟡 In Progress |
| Generic type instantiation             | ⚪ Not Started |

The [type checker](crates/typhon-analyzer/src/type_checker/checker.rs) performs expression inference
and validation, but some non-callable and invalid-operand cases fall back to `Any`. The
[constraint solver](crates/typhon-analyzer/src/types/constraints.rs) has partial compatibility
checks; attribute/method constraints and inference integration are unfinished. The
[type environment](crates/typhon-analyzer/src/types/environment.rs) reserves substitution state
without a complete inference implementation.

[Logical expressions](crates/typhon-analyzer/src/type_checker/selection.rs) narrow the set of
possible result types. For example, if `x` is `int | None`, `x or 0` has type `int`. This does not
narrow `x` throughout the surrounding control flow.

[Basic subtyping](crates/typhon-analyzer/src/types/type.rs) and
[subtyping tests](crates/typhon-analyzer/tests/type_system.rs) cover reflexivity, optional/union
relationships, `Any`, and `Never`. General class/protocol subtyping is not established.

## Middle-end

| Feature                                                                           | Status         |
| --------------------------------------------------------------------------------- | -------------- |
| [Intermediate representation (IR) design](#intermediate-representation-ir-design) | 🟡 In Progress |
| [Type inference engine](#type-inference-engine)                                   | 🟡 In Progress |
| [Static analysis framework](#static-analysis-framework)                           | 🟡 In Progress |
| [Optimization passes](#optimization-passes)                                       | 🟡 In Progress |

### Intermediate representation (IR) design

| Feature                             | Status         |
| ----------------------------------- | -------------- |
| IR node structure                   | 🟢 Complete    |
| Control flow representation         | 🟢 Complete    |
| Static Single Assignment (SSA) form | 🟡 In Progress |

[SSA construction](crates/typhon-mir-optimizer/src/passes/ssa.rs) includes dominance-based phi
insertion and renaming routines.
[Phi operand updates](crates/typhon-mir-optimizer/src/passes/ssa.rs) are unfinished, and the
[pass manager](crates/typhon-mir-optimizer/src/pass_manager.rs) does not currently invoke SSA
construction. Core IR structures exist independently of complete SSA behavior.

### Type inference engine

| Feature                   | Status         |
| ------------------------- | -------------- |
| Constraint generation     | 🟡 In Progress |
| Constraint solving        | 🟡 In Progress |
| Type variable unification | ⚪ Not Started |

These entries track the same analyzer-owned inference work summarized under
[type checking](#type-checking-system), not an additional middle-end inference implementation. The
[constraint API and solver](crates/typhon-analyzer/src/types/constraints.rs) exist as partial
infrastructure. The checker invokes the solver when finishing, but does not populate it through
`add_constraint`. The `unify` helper checks compatibility rather than implementing complete
type-variable binding, and the substitution state is not populated by a general unification engine.

### Static analysis framework

| Feature               | Status         |
| --------------------- | -------------- |
| Constant propagation  | 🟡 In Progress |
| Reachability analysis | 🟡 In Progress |
| Alias analysis        | ⚪ Not Started |
| Taint analysis        | ⚪ Not Started |

[Constant tracking](crates/typhon-mir-optimizer/src/passes/constant_fold.rs) and
[reachable-block traversal](crates/typhon-mir-optimizer/src/passes/dead_code.rs) are implemented for
optimizer passes.
[CFG, dominance, liveness, use-def, and dataflow infrastructure](crates/typhon-mir-optimizer/src/analysis.rs)
also exists. This does not establish a complete general-purpose analysis framework.

### Optimization passes

| Feature               | Status         |
| --------------------- | -------------- |
| Constant folding      | 🟡 In Progress |
| Function inlining     | 🟡 In Progress |
| Dead code elimination | 🟡 In Progress |
| Loop optimizations    | ⚪ Not Started |

[Constant folding](crates/typhon-mir-optimizer/src/passes/constant_fold.rs) and
[dead-code elimination](crates/typhon-mir-optimizer/src/passes/dead_code.rs) run through the pass
manager, with correctness and coverage limits still to establish.
[Inlining](crates/typhon-mir-optimizer/src/passes/inline.rs) has scaffolding only: eligibility
returns `false`, and call-site replacement is unimplemented. Its configuration and statistics are
not evidence of working inlining.

## Backend

| Feature                                                             | Status         |
| ------------------------------------------------------------------- | -------------- |
| [MIR Design and Implementation](#mir-design-and-implementation)     | 🟡 In Progress |
| [AST to MIR Lowering](#ast-to-mir-lowering)                         | 🟡 In Progress |
| [LLVM integration](#llvm-integration)                               | 🟡 In Progress |
| [Code generation](#code-generation)                                 | 🟡 In Progress |
| [Platform-specific optimizations](#platform-specific-optimizations) | 🟡 In Progress |

### MIR Design and Implementation

**Status:** 🟡 In Progress

Core functionality implemented in [`typhon-mir`](crates/typhon-mir) crate:

| Feature                                   | Status      | Notes                                                                                |
| ----------------------------------------- | ----------- | ------------------------------------------------------------------------------------ |
| MIR type system (13 type variants)        | 🟢 Complete | Int, Float, Bool, Str, Object, Function, Closure, Tuple, List, Dict, Ref, None, Void |
| MIR instruction set (20+ instructions)    | 🟢 Complete | Arithmetic, memory, object ops, calls, control flow                                  |
| Basic blocks and control flow graph (CFG) | 🟢 Complete | Explicit terminators, predecessor/successor tracking                                 |
| Function representation                   | 🟢 Complete | Parameters, locals, entry blocks                                                     |
| Module structure                          | 🟢 Complete | Compilation unit with functions and globals                                          |
| Builder API                               | 🟢 Complete | Ergonomic MIR construction                                                           |
| Pretty-printer                            | 🟢 Complete | Human-readable debug output                                                          |

The completed rows describe the [MIR types](crates/typhon-mir/src/types.rs),
[instructions](crates/typhon-mir/src/instr.rs), and [builder](crates/typhon-mir/src/builder.rs), not
full semantic validation or backend support for every variant.
[SSA construction](#intermediate-representation-ir-design) and downstream instruction coverage
remain incomplete. For example, the backend rejects exception-aware `Invoke` instructions.

### AST to MIR Lowering

**Status:** 🟡 In Progress

Core functionality implemented in [`typhon-mir-builder`](crates/typhon-mir-builder) crate:

| Feature                       | Status         | Notes                                                                                                |
| ----------------------------- | -------------- | ---------------------------------------------------------------------------------------------------- |
| Expression lowering           | 🟡 In Progress | Selected literals, variable/access expressions, operations, and calls; other AST forms are rejected. |
| Statement lowering            | 🟡 In Progress | Typed locals, assignments, returns, expression statements, functions and selected control flow.      |
| Function lowering             | 🟢 Complete    | Parameters, body, recursive functions                                                                |
| Control flow (if/while)       | 🟢 Complete    | Module MIR supports `if`/`elif`/`else` and `while`/`else`. Native entries still reject loops.        |
| Break/continue support        | 🟢 Complete    | Loop control flow                                                                                    |
| Class lowering                | 🟡 In Progress | Method mangling and field-discovery routines exist; complete class execution is not established.     |
| Closure lowering              | 🟡 In Progress | Capture/environment lowering routines exist; complete native closure support is not established.     |
| Field extraction              | 🟢 Complete    | Analyze `__init__` for `self.x` patterns                                                             |
| Semantic analysis integration | 🟡 In Progress | CLI builds supply semantic results; some type queries still default to `Object`.                     |
| Name classification           | 🟢 Complete    | Local/captured/global/builtin resolution                                                             |
| Type queries                  | 🟢 Complete    | Query expression and variable types from type environment                                            |

**Future Enhancements:**

| Feature           | Status         | Notes                                                                                     |
| ----------------- | -------------- | ----------------------------------------------------------------------------------------- |
| Decorator support | ⚪ Not Started | Decorator syntax is represented in the AST; application during lowering is unimplemented. |
| Keyword arguments | ⚪ Not Started | Dictionary unpacking infrastructure                                                       |
| For loop lowering | ⚪ Not Started | Iterator protocol + exception handling                                                    |

The [expression dispatcher](crates/typhon-mir-builder/src/expressions/lowerer.rs) and
[statement dispatcher](crates/typhon-mir-builder/src/statements/lowerer.rs) define the supported
subset. [Module lowering](crates/typhon-mir-builder/src/modules.rs) rejects top-level forms other
than function declarations. Individual lowering routines can support forms that module builds do
not.

[Short-circuit lowering](crates/typhon-mir-builder/src/expressions/logical.rs) evaluates the right
operand of `and` or `or` only when needed. Conditions branch directly to their destinations. When
multiple operands can supply the result, a `Phi` instruction selects the value from the branch
taken.

### LLVM integration

| Feature                    | Status         |
| -------------------------- | -------------- |
| Type mapping to LLVM types | 🟡 In Progress |
| IR translation to LLVM IR  | 🟡 In Progress |
| LLVM optimization passes   | ⚪ Not Started |

[Type mapping](crates/typhon-codegen-llvm/src/types.rs) and
[LLVM module generation](crates/typhon-codegen-llvm/src/compilation.rs) are implemented for a
subset, including module verification. Unsupported instructions still produce errors. Target-machine
optimization-level settings alone do not establish an explicit LLVM optimization-pass pipeline.

Module IR, module objects and standalone builds share a
[native representation check](crates/typhon-codegen-llvm/README.md#value-representations) for
closed, acyclic functions returning `int` or `None`. Module functions outside that subset retain
runtime layouts. Standalone builds reject unsupported entries. Arbitrary-precision integer promotion
is not implemented.

The [backend](crates/typhon-codegen-llvm/README.md#object-representation) rejects logical
expressions that would combine an unboxed boolean (`i1`) and an object pointer (`ptr`) in a single
`Phi`.

### Code generation

| Feature                         | Status         |
| ------------------------------- | -------------- |
| Function compilation            | 🟡 In Progress |
| Global variable handling        | ⚪ Not Started |
| Dynamic dispatch implementation | ⚪ Not Started |
| Exception handling code         | ⚪ Not Started |
| Object file emission            | 🟡 In Progress |
| Native executable linking       | 🟡 In Progress |

The [LLVM backend](crates/typhon-codegen-llvm/README.md#standalone-executables) emits a host object
and links a standalone entry returning `int` or `None` without the Typhon runtime. Native builds
support integer and boolean locals, integer comparisons, conditional branches, early returns and
short-circuit conditions. The backend proves that every executed addition, subtraction and negation
fits in signed 64-bit storage. Explicit `int | None` results, general arithmetic, loops, calls,
global access and exception handling remain unsupported on this path. The
[runtime ABI](#native-runtime-abi-integration) remains unresolved.

### Platform-specific optimizations

| Feature                         | Status         |
| ------------------------------- | -------------- |
| Target-specific code generation | 🟡 In Progress |
| ABI compliance                  | ⚪ Not Started |

The [backend](crates/typhon-codegen-llvm/src/compilation.rs) constructs an LLVM target machine using
target triple, CPU, features, and optimization settings. Native initialization and object-generation
routines do not establish cross-platform portability or verified ABI compliance.

## Runtime System

| Feature                                                               | Status         |
| --------------------------------------------------------------------- | -------------- |
| [Memory management implementation](#memory-management-implementation) | 🟡 In Progress |
| [Runtime type information system](#runtime-type-information-system)   | 🟡 In Progress |
| [Exception handling mechanism](#exception-handling-mechanism)         | ⚪ Not Started |
| [Concurrency model](#concurrency-model)                               | ⚪ Not Started |
| [Foreign function interface (FFI)](#foreign-function-interface-ffi)   | ⚪ Not Started |
| [Native runtime ABI integration](#native-runtime-abi-integration)     | 🟡 In Progress |

## Memory management implementation

| Feature                        | Status         |
| ------------------------------ | -------------- |
| Reference counting system      | 🟡 In Progress |
| Cycle detection                | ⚪ Not Started |
| Garbage collection integration | ⚪ Not Started |
| Memory allocation strategies   | ⚪ Not Started |

[Counter helpers](crates/typhon-runtime/src/memory.rs) and Rust-managed runtime values exist, but
the memory manager returns null from allocation and has no collection implementation. No cycle
detector is implemented in tracked runtime source. Runtime declarations and `Rc`-backed values do
not establish memory management for generated native programs.

## Runtime type information system

| Feature                        | Status         |
| ------------------------------ | -------------- |
| Type representation at runtime | 🟢 Complete    |
| Dynamic type checking          | ⚪ Not Started |
| Type reflection capabilities   | ⚪ Not Started |

The completed representation item refers to the current
[runtime value enum](crates/typhon-runtime/src/object.rs), not a complete native type-information,
dynamic-checking, or reflection system.

## Exception handling mechanism

| Feature                   | Status         |
| ------------------------- | -------------- |
| Exception class hierarchy | ⚪ Not Started |
| Stack unwinding           | ⚪ Not Started |
| Exception propagation     | ⚪ Not Started |

## Concurrency model

| Feature                    | Status         |
| -------------------------- | -------------- |
| Thread management          | ⚪ Not Started |
| Async/await implementation | ⚪ Not Started |
| Synchronization primitives | ⚪ Not Started |

## Foreign function interface (FFI)

| Feature            | Status         |
| ------------------ | -------------- |
| C function calling | ⚪ Not Started |
| Data marshalling   | ⚪ Not Started |
| Callback support   | ⚪ Not Started |

## Native runtime ABI integration

| Feature                         | Status         |
| ------------------------------- | -------------- |
| LLVM runtime declarations       | 🟡 In Progress |
| Native runtime implementation   | 🟡 In Progress |
| Runtime object-layout agreement | ⚪ Not Started |
| Linked runtime ABI verification | ⚪ Not Started |

[LLVM runtime declarations](crates/typhon-codegen-llvm/src/runtime.rs) and
[object layouts](crates/typhon-codegen-llvm/src/object_layout.rs) exist. The
[C stubs](crates/typhon-runtime/runtime.c) use integer values where LLVM expects object pointers for
`typhon_int_new` and `typhon_add`. The
[ABI mismatch](crates/typhon-runtime/README.md#native-runtime-compatibility) is not detected by IR
verification or symbol resolution. Native object allocation and reference counting remain
unimplemented in the stubs.

## Standard Library

| Feature                                                                     | Status         |
| --------------------------------------------------------------------------- | -------------- |
| [Core data structures and algorithms](#core-data-structures-and-algorithms) | 🟡 In Progress |
| [I/O and filesystem operations](#io-and-filesystem-operations)              | ⚪ Not Started |
| [String and text processing](#string-and-text-processing)                   | ⚪ Not Started |
| [Networking capabilities](#networking-capabilities)                         | ⚪ Not Started |
| [Concurrency utilities](#concurrency-utilities)                             | ⚪ Not Started |
| [Math and numerical operations](#math-and-numerical-operations)             | ⚪ Not Started |

## Core data structures and algorithms

| Feature                           | Status         |
| --------------------------------- | -------------- |
| Lists, tuples, sets, dictionaries | 🟡 In Progress |
| Iterators and generators          | ⚪ Not Started |
| Common algorithms                 | ⚪ Not Started |

The [standard-library collections](crates/typhon-stdlib/src/collections.rs) provide basic list and
dictionary operations; dictionary retrieval and complete collection APIs are absent. Tuple and set
implementations are not present there or in the
[runtime value enum](crates/typhon-runtime/src/object.rs). AST/MIR collection representations do not
establish working language-level collection support.

## I/O and filesystem operations

| Feature              | Status         |
| -------------------- | -------------- |
| File handling        | ⚪ Not Started |
| Directory operations | ⚪ Not Started |
| Stream abstractions  | ⚪ Not Started |

## String and text processing

| Feature             | Status         |
| ------------------- | -------------- |
| Unicode support     | ⚪ Not Started |
| Regular expressions | ⚪ Not Started |
| Text formatting     | ⚪ Not Started |

## Networking capabilities

| Feature                 | Status         |
| ----------------------- | -------------- |
| Socket API              | ⚪ Not Started |
| HTTP client/server      | ⚪ Not Started |
| Other network protocols | ⚪ Not Started |

## Concurrency utilities

| Feature      | Status         |
| ------------ | -------------- |
| Thread pools | ⚪ Not Started |
| Futures      | ⚪ Not Started |
| Channels     | ⚪ Not Started |

## Math and numerical operations

| Feature                | Status         |
| ---------------------- | -------------- |
| Basic math functions   | ⚪ Not Started |
| Statistical operations | ⚪ Not Started |
| Numerical algorithms   | ⚪ Not Started |

## Development Tools

| Feature                                                                             | Status         |
| ----------------------------------------------------------------------------------- | -------------- |
| [Command-line interface](#command-line-interface)                                   | 🟡 In Progress |
| [Language server protocol implementation](#language-server-protocol-implementation) | 🟡 In Progress |
| [Interactive REPL](#interactive-repl)                                               | 🟡 In Progress |
| [Debugger integration](#debugger-integration)                                       | ⚪ Not Started |
| [Package management system](#package-management-system)                             | ⚪ Not Started |

## Command-line interface

| Feature                       | Status         |
| ----------------------------- | -------------- |
| Compiler invocation           | 🟡 In Progress |
| Project management            | ⚪ Not Started |
| Build configuration           | ⚪ Not Started |
| Semantic validation in builds | 🟢 Complete    |
| Native executable output      | 🟡 In Progress |
| Program execution             | ⚪ Not Started |

The [direct compiler](crates/typhon-compiler/README.md#direct-compiler) builds one explicit file in
the working directory by default. `--check` stops after analysis and `--emit-llvm` requests IR.

The [build command](crates/typhon/src/commands/build.rs) runs the same validation as
[check](crates/typhon/src/commands/check.rs) before validating a standalone entry or emitting module
IR with `--emit-llvm`. The command [run](crates/typhon/src/commands/run.rs) reports unimplemented
execution and returns a nonzero status. The [CLI README](crates/typhon/README.md) describes the
available commands. The [CLI specification](docs/cli/SPEC.md) describes the proposed interface, not
implementation status.

## Language server protocol implementation

| Feature             | Status         |
| ------------------- | -------------- |
| Code completion     | 🟡 In Progress |
| Go-to-definition    | ⚪ Not Started |
| Error highlighting  | 🟡 In Progress |
| Refactoring support | ⚪ Not Started |

[Completion](crates/typhon-lsp/src/handlers.rs) covers keyword/builtin matching and line-scanned
top-level functions rather than full semantic scope or member completion. The definition handler
unconditionally returns `None`. [Diagnostics](crates/typhon-lsp/src/server.rs) forward parser/lexer
errors; semantic diagnostics are not integrated.

## Interactive REPL

| Feature                    | Status         |
| -------------------------- | -------------- |
| Incremental code execution | ⚪ Not Started |
| History management         | 🟡 In Progress |
| Auto-completion            | ⚪ Not Started |

The [interactive shell](crates/typhon-repl/src/repl.rs) reads input and loads, updates, and saves
history. Its evaluator only prints an unimplemented message; history support does not imply
incremental program execution. Custom completion is not implemented.

## Debugger integration

| Feature             | Status         |
| ------------------- | -------------- |
| Breakpoints         | ⚪ Not Started |
| Variable inspection | ⚪ Not Started |
| Step execution      | ⚪ Not Started |

## Package management system

| Feature               | Status         |
| --------------------- | -------------- |
| Dependency resolution | ⚪ Not Started |
| Version management    | ⚪ Not Started |
| Package distribution  | ⚪ Not Started |

## Documentation & Resources

| Feature                                                           | Status         |
| ----------------------------------------------------------------- | -------------- |
| [Language reference manual](#language-reference-manual)           | 🟡 In Progress |
| [API documentation](#api-documentation)                           | 🟡 In Progress |
| [Tutorials and migration guides](#tutorials-and-migration-guides) | ⚪ Not Started |
| [Example projects](#example-projects)                             | 🟡 In Progress |

## Language reference manual

| Feature                    | Status         |
| -------------------------- | -------------- |
| Syntax reference           | 🟢 Complete    |
| Type system documentation  | 🟡 In Progress |
| Semantic rules             | 🟡 In Progress |
| Standard library reference | ⚪ Not Started |

The [specification](docs/language/SPECIFICATION.md) includes draft type-system and semantic
sections. The syntax entry refers to the written [grammar](docs/language/GRAMMAR.md), not verified
parser/native conformance. A complete standard-library API reference remains absent.

## API documentation

| Feature             | Status         |
| ------------------- | -------------- |
| Function signatures | 🟡 In Progress |
| Type definitions    | 🟡 In Progress |
| Usage examples      | 🟡 In Progress |

Public Rustdoc and crate usage examples already exist, including the
[AST API](crates/typhon-ast/src/ast.rs) and [parser usage](crates/typhon-parser/README.md#usage).
Coverage, accuracy, and a complete reference are not established by their presence.

## Tutorials and migration guides

| Feature                          | Status         |
| -------------------------------- | -------------- |
| Getting started guide            | ⚪ Not Started |
| Python to Typhon migration guide | ⚪ Not Started |
| Advanced language features       | ⚪ Not Started |

## Example projects

| Feature                       | Status         |
| ----------------------------- | -------------- |
| Simple applications           | 🟡 In Progress |
| Libraries                     | ⚪ Not Started |
| Best practices demonstrations | ⚪ Not Started |

[Example source programs](examples/) are checked in. Their presence does not establish validated
native applications while executable output and execution remain incomplete.

## Testing Infrastructure

| Feature                                                     | Status         |
| ----------------------------------------------------------- | -------------- |
| [Unit testing framework](#unit-testing-framework)           | 🟡 In Progress |
| [Compiler test suite](#compiler-test-suite)                 | 🟡 In Progress |
| [Runtime test suite](#runtime-test-suite)                   | 🟡 In Progress |
| [Standard library test suite](#standard-library-test-suite) | 🟡 In Progress |
| [Performance benchmarks](#performance-benchmarks)           | 🟡 In Progress |
| [CI verification](#ci-verification)                         | ⚪ Not Started |
| [Policy enforcement coverage](#policy-enforcement-coverage) | 🟡 In Progress |

## Unit testing framework

| Feature              | Status         |
| -------------------- | -------------- |
| Test discovery       | 🟢 Complete    |
| Assertion utilities  | 🟢 Complete    |
| Mocking capabilities | ⚪ Not Started |

## Compiler test suite

| Feature                            | Status         |
| ---------------------------------- | -------------- |
| Frontend tests                     | 🟡 In Progress |
| Middle-end tests                   | 🟡 In Progress |
| Backend tests                      | 🟡 In Progress |
| Native executable acceptance tests | 🟡 In Progress |

Tracked suites cover [frontend behavior](crates/typhon-parser/tests/),
[lowering](crates/typhon-mir-builder/tests/), [optimization](crates/typhon-mir-optimizer/tests/),
and [LLVM IR/object generation](crates/typhon-codegen-llvm/tests/).
[Cross-stage tests](crates/typhon-compiler/tests/pipeline.rs) compile source through semantic
analysis to MIR or verified LLVM IR and check which stage rejects unsupported programs.
[CLI tests](crates/typhon/tests/cli.rs) and
[direct compiler tests](crates/typhon-compiler/tests/tyc.rs) also build standalone programs and
check executable output, exit status and cleanup. These tests do not establish full runtime or
language conformance.

## Runtime test suite

| Feature                                     | Status         |
| ------------------------------------------- | -------------- |
| Memory management tests                     | ⚪ Not Started |
| Exception handling tests                    | ⚪ Not Started |
| Concurrency tests                           | ⚪ Not Started |
| Collection formatting and error propagation | 🟡 In Progress |

[Formatting regressions](crates/typhon-runtime/tests/formatting.rs) cover lists, dictionaries,
bounded writes, and error propagation; runtime initialization/version smoke tests also exist. Those
do not establish the separate memory-management, exception, or concurrency test suites.

## Standard library test suite

| Feature                | Status         |
| ---------------------- | -------------- |
| API conformance tests  | ⚪ Not Started |
| Edge case testing      | ⚪ Not Started |
| Compatibility testing  | ⚪ Not Started |
| Version smoke coverage | 🟡 In Progress |

The [standard-library test module](crates/typhon-stdlib/src/version.rs) checks a nonempty version
string. This is test scaffolding, not behavioral API conformance, edge-case coverage, or
compatibility verification. The detailed behavioral suites remain unimplemented.

## Performance benchmarks

| Feature             | Status         |
| ------------------- | -------------- |
| Compilation speed   | 🟡 In Progress |
| Runtime performance | ⚪ Not Started |
| Memory usage        | ⚪ Not Started |

A [Criterion target](crates/typhon-parser/Cargo.toml) and
[parser microbenchmarks](crates/typhon-parser/benches/parser.rs) exist. They reject parse errors
before timing parsing and size scaling, not whole-compiler performance or memory consumption. No
measured native-runtime performance or memory-usage baseline is established by these benchmark
sources.

## CI verification

| Feature                                     | Status         |
| ------------------------------------------- | -------------- |
| Tracked verification workflows              | 🟢 Complete    |
| Automated workspace and documentation gates | 🟡 In Progress |

The [workflows](.github/workflows/) cover builds, tests and doctests, formatting, linting, and
dependency policy. CI builds Rust API documentation with warnings denied and checks Markdown
formatting, linting, local paths, and anchors. Manual lint runs on `main` also check public links.
CI does not publish a documentation site. See
[contributor verification](CONTRIBUTING.md#full-quality-gate) for the local gate. Workflow coverage
does not indicate the result of any particular run.

## Policy enforcement coverage

| Feature                                         | Status         |
| ----------------------------------------------- | -------------- |
| Configured formatting, Cargo, and Clippy checks | 🟢 Complete    |
| Source-aware structure and fixture enforcement  | 🟢 Complete    |
| Compiler-boundary and snapshot review checks    | 🟡 In Progress |

[Tydi](tools/tydi/README.md) checks Rust structure, spacing, workspace manifests, and test and
fixture conventions alongside rustfmt and Clippy. The [workspace policy](tydi.toml) makes all
`tests.*` and `fixtures.*` findings blocking. File cohesion remains advisory. These checks do not
replace review of test intent, coverage, or compiler semantics.

Tydi rejects missing and generic `rstest` case descriptions. The
[stage dependency report](docs/architecture/compiler-testing.md#stage-dependency-report) warns about
stage-boundary violations. Cross-stage tests have a dedicated package. Automated snapshot review
gates are not in place.
