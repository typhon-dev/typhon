# typhon-analyzer

Semantic analysis infrastructure for the Typhon compiler.

This crate provides symbol table management, type system infrastructure, name resolution, type
checking, type inference, and semantic validation used throughout the Typhon compiler pipeline.

## Architecture

The crate is organized into the following modules:

- **`symbol`**: Symbol table implementation with scopes and symbol management
  - `Scope`, `ScopeId`, `ScopeKind`: Scope representation and identification
  - `Symbol`, `SymbolKind`, `SymbolFlags`: Symbol metadata and properties
  - `SymbolTable`: Main symbol table with scope management and name resolution

- **`types`**: Type system infrastructure
  - `Type`: Comprehensive type enum covering all Typhon types
  - `TypeId`: Unique type identifier
  - `TypeEnvironment`: Tracks type information during analysis

- **`error`**: Semantic error types
  - `SemanticError`: Enumeration of all semantic errors with associated data

- **`context`**: Unified semantic analysis context
  - [`AnalysisContext`](src/context.rs): Combines the symbol table and type environment

- **`analysis`**: Control flow and dataflow analysis
  - `control_flow`: Control Flow Graph (CFG) construction with basic blocks
  - `definite_assignment`: Forward dataflow analysis tracking variable initialization
  - `dead_code`: Unreachability analysis and unused variable detection
  - [`entry`](src/analysis/entry.rs): Standalone entry validation for native requests only. It
    rejects `while` in the entry body before lowering, even when a `break` would remove the loop
    backedge. Ordinary module checking does not impose this restriction.

- **[`visitors`](src/visitors.rs)**: Re-exports the four analysis passes
  - `SymbolCollector`: Collects symbol definitions
  - `NameResolver`: Resolves references and analyzes closures
  - `TypeChecker`: Checks and infers types
  - `SemanticValidator`: Validates control flow, definite assignment, and context rules

## Analysis Pipeline

The semantic analysis follows a four-pass architecture:

```mermaid
flowchart TD
    A[AST Input] --> B[1. Symbol Collection]
    B --> |Scope Hierarchy| C[2. Name Resolution]
    C --> |Resolved References| D[3. Type Checking]
    D --> |Type Information| E[4. Semantic Validation]
    E --> F[Validated AST + Context]

    B1[Symbol Declarations<br/>Scope Structure<br/>Scoping Rules] -.-> B
    C1[LEGB Lookup<br/>Closure Analysis<br/>Type Annotations] -.-> C
    D1[Type Inference<br/>Constraint Solving<br/>Operator Validation] -.-> D
    E1[Control Flow Graphs<br/>Definite Assignment<br/>Dead Code Detection<br/>Context Validation] -.-> E
```

### Pass 1: Symbol Collection

- Traverses AST collecting all symbol declarations
- Builds hierarchical scope structure
- Handles scoping (hoisting, isolation)

### Pass 2: Name Resolution

- Resolves all identifier references
- Performs LEGB scope chain lookup
- Analyzes closures and variable captures
- Resolves type annotations

### Pass 3: Type Checking

- Infers types for expressions
- Checks both operands of `and` and `or`, even when one cannot execute. In `flag and x or y`, only
  `x` and `y` can supply the result. This narrowing applies to the expression, not to variable types
  in subsequent statements.
- Validates operator usage
- Checks assignments and direct calls to known functions. For fixed positional and named arguments,
  the checker compares known primitive types and their unions. It does not fully bind calls with
  unpacked arguments or validate all nonprimitive argument types.
- Solves type constraints

### Pass 4: Semantic Validation

- Builds control flow graphs
- Analyzes definite assignment
- Detects dead code
- Validates `break`, `continue` and `return` in context. For both `for` and `while`, the
  [validator](src/semantic_validator/statements.rs) checks `else` outside the completed loop. A
  `break` or `continue` in that suite needs an enclosing loop.
- Validates method/attribute existence

### Standalone entry validation

After the four passes, executable requests call [`validate_entry`](src/analysis/entry.rs). It
returns the declaration ID of an eligible local `main` or a diagnostic with a source span. This
additional check does not require libraries or ordinary module IR requests to define an entry point.

## Local Invariants

This crate owns semantic analysis infrastructure: symbols, type environment, name resolution, type
checking, inference, and semantic validation.

- Keep type inference separate from type checking when adding behavior
- Mirror `typhon-ast` node-family structure in analyzer passes such as symbol collection, name
  resolution, type checking, and semantic validation
- Apply compiler-stage boundaries for parser, LLVM, and runtime separation
- Treat analyzer diagnostics and behavior as language semantics; update tests and docs when they
  change
- Keep symbol table, scope, and type environment APIs explicit and testable
- Preserve APIs needed by the LSP for incremental document analysis
- Avoid global mutable analysis state unless it is explicitly scoped and invalidated
- Prefer deterministic pass ordering and stable diagnostics

See [compiler stage boundaries](../../docs/architecture/compiler-stage-boundaries.md) and
[AST node-family mirroring](../../docs/conventions/compiler.md).
