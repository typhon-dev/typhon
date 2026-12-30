# typhon-mir

Mid-level Intermediate Representation (MIR) for the Typhon compiler.

MIR represents typed operations and control flow between lowering and code generation. A function
can load from and store to mutable locals. A unique ID for each result does not make those locals
single-assignment.

MIR can represent static single assignment (SSA) form with `Phi` instructions at control-flow joins.
The [optimizer](../typhon-mir-optimizer/README.md#current-behavior) does not yet complete or
automatically run SSA construction. Consumers cannot assume that a function is in SSA form.

## Value identity

Each `MirInstr` pairs a `MirOp` with an optional function-local `ValueId`. Use `emit_value` for
operations that define a result and `emit_effect` for stores, reference-count changes and other
operations without a result. Calls returning `None` define a value; calls returning `Void` do not. A
call can have side effects even when it produces a result.

Read `instr.result()` rather than counting instructions. IDs can have gaps, and moving an
instruction does not renumber its result. The [value validator](src/validation.rs) rejects duplicate
definitions and undefined operands, including references from terminators. It does not check types,
dominance or whether phi inputs match predecessor edges.

## Architecture

The crate is organized into the following modules:

- **[`types`](src/types.rs)**: MIR type system
  - [`MirType`](src/types.rs): 13-variant type enum (Int, Float, Bool, Str, None, Object, Function,
    Closure, Tuple, List, Dict, Ref, Void)
  - [`TypeId`](src/types.rs): Unique identifier for class types

- **[`instr`](src/instr.rs)**: MIR instructions and identifiers
  - [`MirOp`](src/instr.rs): 20+ operation variants covering:
    - Memory management (IncRef, DecRef)
    - Object operations (AllocObject, GetAttr, SetAttr, GetItem, SetItem)
    - Function calls (Call, MethodCall)
    - Constants and loads (Const, Load, Store, LoadGlobal, StoreGlobal)
    - Arithmetic (BinOp, UnOp)
    - Type operations (Cast, InstanceOf)
    - Closure operations (CreateClosure, GetCapture, SetCapture)
    - SSA (Phi nodes)
  - [`Terminator`](src/instr.rs): Control flow terminators (Branch, CondBranch, Invoke, Raise,
    Return, Unreachable)
  - [`MirConst`](src/instr.rs): Constant values (Bool, Int, Float, Str, None)
  - [`ValueId`](src/instr.rs): Identifier for a value within a function
  - [`LocalId`](src/instr.rs): Unique identifier for local variables
  - [`BasicBlockId`](src/instr.rs): Unique identifier for basic blocks
  - [`BinOpKind`](src/instr.rs): Binary operation kinds (Add, Sub, Mul, Div, etc.)
  - [`UnOpKind`](src/instr.rs): Unary operation kinds (Neg, Not, BitNot)

- **[`block`](src/block.rs)**: Basic blocks and control flow
  - [`BasicBlock`](src/block.rs): Single-entry, single-exit code blocks with:
    - Instruction sequence
    - Terminator
    - Predecessor/successor tracking
    - Optional landing pad for exception handling

- **[`function`](src/function.rs)**: Function representation
  - [`MirFunction`](src/function.rs): Complete function with parameters, locals, basic blocks,
    captures
  - [`MirParam`](src/function.rs): Function parameter (name, type, local ID)
  - [`MirLocal`](src/function.rs): Local variable (name, type, mutability)
  - [`MirCapture`](src/function.rs): Captured variable for closures

- **[`module`](src/module.rs)**: Module and global definitions
  - [`MirModule`](src/module.rs): Compilation unit containing:
    - Functions ([`Vec<MirFunction>`](src/function.rs))
    - Global variables ([`Vec<MirGlobal>`](src/module.rs))
    - Type definitions ([`Vec<MirTypeDef>`](src/module.rs))
    - Value name mapping ([`value_names`](src/module.rs)) for debug information
  - [`MirGlobal`](src/module.rs): Global variable with type, initializer, mutability
  - [`MirTypeDef`](src/module.rs): Class definition with fields, methods, inheritance
  - [`MirField`](src/module.rs): Type field (name, type, offset)
  - [`MethodInfo`](src/module.rs): Method metadata for classes

- **[`builder`](src/builder.rs)**: Builder API for constructing MIR
  - [`FunctionBuilder`](src/builder.rs): Ergonomic API for building MIR functions
  - Block creation, instruction emission, local/value allocation

- **[`pretty`](src/pretty.rs)**: Pretty-printing and debugging
  - Human-readable MIR output for debugging
  - `Display` implementations for modules, functions, blocks, instructions, and terminators

## Local Invariants

This crate owns the Mid-level Intermediate Representation data model.

- Keep MIR independent from parser details and LLVM implementation details
- Preserve explicit control-flow graph structure: basic blocks must have valid terminators
- Preserve SSA-related invariants expected by validators and optimization passes
- Prefer builders or focused constructors for MIR mutation rather than ad hoc field mutation
- Keep pretty-printer output deterministic and suitable for snapshots
- Changes to MIR shape affect analyzer lowering, optimizer, and codegen; update all consumers
- Keep external APIs one clear module segment deep where practical
- Avoid root-level `lib.rs` re-exports that hide MIR module ownership
- Document public MIR types, IDs, instructions, terminators, and module/function structures

See [compiler stage boundaries](../../docs/architecture/compiler-stage-boundaries.md).

## MIR Design Principles

- **Typed**: Parameters, locals, return values, and many instructions carry type information
- **Explicit Control Flow**: Basic blocks with explicit terminators form Control Flow Graph (CFG)
- **Typhon Semantics**: Direct representation of Typhon operations (attribute access, method calls,
  object model)
- **Optimization Substrate**: Suitable for constant folding, dead code elimination, inlining, and
  escape analysis
