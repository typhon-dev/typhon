# typhon-codegen-llvm

This crate translates supported Typhon mid-level intermediate representation (MIR) to verified LLVM
IR. It can also emit object bytes and invoke a system linker.

## Value representations

The backend chooses a layout for each function, not for each output format. Module IR, module
objects and standalone builds use the [same proof](src/native.rs) for functions with no parameters
or captures, acyclic control flow and an `int` or `None` result. The validator checks branch
targets, supported operations and return types across all blocks. It follows the terminators, not
block storage order or cached successor lists.

With no arguments, calls or external inputs, the validator can determine which path executes. It
tracks integer and boolean values and local stores along that path. It rejects reads before
initialization and checks every executed addition, subtraction and negation for overflow, even when
a later store overwrites the result. It does not evaluate skipped arithmetic.

For example, a function returning `42` directly returns an LLVM `i64`. A proven `None` result uses
an empty LLVM struct (`{}`). If the proof fails, module translation retains the runtime layout for
that function, using pointers for both types. A function taking an integer parameter therefore still
uses the runtime even if another function in the module returns an `i64`. Booleans always use `i1`.
These layouts are not a stable C ABI. The proof neither restricts the language's `int` type to 64
bits nor implements arbitrary-precision arithmetic.

## Standalone executables

[`compile_native`](src/compilation.rs) requires the selected entry to pass the native proof. It
reports an error rather than falling back to runtime calls. Only standalone builds add a platform
[entry wrapper](src/functions.rs). It calls the internal Typhon function once and converts the
integer result to the host's `i32` process status or returns 0 for `None`. `NativeObject::link` uses
the same temporary workspace and final rename as `compile_to_executable`. This path does not call
the Typhon runtime.

## Architecture

The crate is organized into the following modules:

- **`compilation`**: MIR module compilation, object emission, and executable linking
  - `compile_module()`, `compile_to_object_file()`, and `compile_to_executable()`
- **`target`**: Native target and linker configuration through `Target`

- **`context`**: Central state management for code generation
  - `CodegenContext`: Manages LLVM context, module, builder, and caches
  - Maps MIR `ValueId`s to LLVM values and tracks types, local variables, and basic blocks
  - Provides helper methods for accessing cached state

- **`types`**: MIR to LLVM type translation
  - `translate_type()`: Converts MIR types to LLVM types
  - Cached translations are local to a function and never select its representation
  - Handles primitives, containers, functions, and closures

- **`object_layout`**: Typhon object memory layout definitions
  - `declare_object_types()`: Declares supported boxed object types in LLVM
  - Defines the common object header with `ref_count` and `type_id`

- **`instructions`**: MIR instruction to LLVM IR translation
  - `translate_instruction()`: Converts individual MIR instructions to LLVM IR
  - Handles constants, memory operations, arithmetic, and object operations
  - Emits calls to runtime functions for supported object operations

- **`blocks`**: Basic block translation
  - `create_basic_blocks()`: Creates LLVM basic blocks for MIR blocks
  - Manages block-to-block control flow

- **`functions`**: Function code generation
  - `generate_function()`: Translates complete MIR functions to LLVM
  - `translate_function_signature()`: Converts function signatures
  - `setup_parameters()`: Allocates and initializes function parameters
  - `allocate_locals()`: Allocates stack space for local variables

- **`runtime`**: Runtime function declarations
  - `declare_runtime_functions()`: Declares external functions used by generated code
  - Declarations do not supply implementations or guarantee compatibility with `typhon-runtime`

- **`error`**: Error types for code generation failures
  - `CodegenError`: Reports translation, verification, target, and linking errors
  - Provides context-rich error messages

## Object Representation

The backend's [boxed object layouts](src/object_layout.rs) share a reference count and a type ID.
The following examples describe the LLVM declarations, not a verified runtime ABI. Primitive values
can also be represented directly.

Boolean parameters, locals and results use `i1`. Native integer comparisons use signed ordering and
produce `i1`. A conditional branch tests an `i1` directly or compares an unboxed `i64` with zero.
For object pointers, the backend [declares](src/runtime.rs) and calls `typhon_is_truthy`, but the
[native runtime](../typhon-runtime/README.md#native-runtime-compatibility) does not implement it.

A logical expression can select between two pointers of different source types, but a join between
`i1` and `ptr` requires a representation the backend does not yet provide. Code generation rejects
that join rather than changing the selected value.

```llvm
%TyphonObject = type {
    i64,    ; ref_count
    i64     ; type_id
}
```

Specific types extend this base structure with additional fields:

```llvm
%TyphonInt = type {
    i64,    ; ref_count
    i64,    ; type_id
    i64     ; value
}

%TyphonFloat = type {
    i64,    ; ref_count
    i64,    ; type_id
    double  ; value
}

%TyphonStr = type {
    i64,    ; ref_count
    i64,    ; type_id
    ptr,    ; data (UTF-8 bytes)
    i64     ; length
}

%TyphonList = type {
    i64,              ; ref_count
    i64,              ; type_id
    ptr,  ; items
    i64,              ; length
    i64               ; capacity
}

%TyphonClosure = type {
    i64,              ; ref_count
    i64,              ; type_id
    ptr,              ; function pointer
    ptr,  ; captured variables
    i64               ; num_captures
}
```

## Code Generation Pipeline

For native values the [instruction translator](src/instructions.rs) negates integers directly. For
runtime values it emits `typhon_sub(typhon_int_new(0), operand)`. It uses the already evaluated
operand, so negation does not repeat a load or call. This translation applies only to integer MIR,
not floating-point or user-defined negation. The runtime declarations suffice for IR verification,
not execution.

Ordinary module translation follows these steps:

1. **Representation**: Choose a layout for each function before translating any signatures
2. **Runtime Setup**: Declare object layouts and runtime functions only if a function needs them
3. **Function Translation**: For each MIR function:
   - Translate function signature
   - Create LLVM basic blocks
   - Allocate parameters and locals
   - Validate MIR value definitions and operands before translating block contents
   - Translate blocks in value dependency order, including unreachable blocks. LLVM blocks retain
     their original layout even when a definition follows its use in storage order.
   - Bind LLVM values to explicit, function-local `ValueId`s. IDs may be sparse or out of order.
     Effects, including calls returning `Void`, have no result ID. A `None` result is still a value.
   - Connect phi inputs after translating all blocks so backedges can reference later definitions.
4. **Verification**: Reject modules that fail LLVM verification. MIR value validation checks for
   duplicate definitions and missing operands, not dominance.
5. **Output**: Print IR or emit an object using an LLVM target machine. The target's optimization
   level configures that machine; the IR path does not run an explicit LLVM optimization pipeline.

## Compilation API

The [compilation module](src/compilation.rs) accepts a borrowed `MirModule`. These functions
illustrate the two output paths for a module supplied by the caller:

```rust
use typhon_codegen_llvm::compilation;
use typhon_codegen_llvm::error::CodegenResult;
use typhon_codegen_llvm::target::Target;
use typhon_mir::module::MirModule;

fn emit_ir(module: &MirModule) -> CodegenResult<String> {
    compilation::compile_module(module)
}

fn emit_object(module: &MirModule) -> CodegenResult<Vec<u8>> {
    compilation::compile_to_object_file(module, &Target::default())
}
```

Both helpers select layouts from the supplied MIR and require no entry point. To run MIR passes
before printing IR, create `ModulePlan::new` before the passes and call `plan.compile_ir` afterward.
The plan checks names, order and signatures and repeats the proof for native functions. Folding an
unsupported operation into a constant cannot silently change a function's return layout.

`Target::default()` uses the host triple, a generic CPU, and no extra linker arguments.
[Target configuration](src/target.rs) also supports an explicit triple, CPU, features, and
optimization level.

`compile_to_executable(module, target, output_path)` invokes a platform-selected linker with
`target.linker_args`. It writes the object and executable in a private temporary directory beside
the destination and replaces the destination only after successful linking. The caller must supply a
suitable entry point and any required runtime libraries. The helper does not discover or link the
Typhon runtime automatically.

The [C runtime stubs](../typhon-runtime/README.md#native-runtime-compatibility) use integers where
the backend expects object pointers. LLVM verifies calls against the declarations in the module, not
the C definitions. Even a successful link does not establish that those calls are safe to run.

## Local Invariants

This crate owns LLVM code generation for optimized MIR.

- Keep LLVM and `inkwell` details inside this crate
- Codegen input should be MIR plus explicit target and codegen configuration
- Keep object layout definitions centralized and synchronized with runtime expectations
- Treat generated IR changes as compiler behavior changes; update tests and snapshots as needed
- Minimize `unsafe` usage and document every unsafe block with `// SAFETY:`
- Keep ownership and lifetime assumptions around LLVM contexts local and documented
- Prefer typed helper methods over repeated low-level builder calls
- Validate function, block, and value mapping assumptions before emitting dependent instructions

See [compiler stage boundaries](../../docs/architecture/compiler-stage-boundaries.md).

## LLVM Version

This crate requires LLVM 23.1. The Inkwell dependency is configured with the
`llvm23-1-force-dynamic` feature. Set `LLVM_SYS_231_PREFIX` to the installation prefix containing
`bin/llvm-config`. See [development setup](../../CONTRIBUTING.md#development-setup) for host
requirements.

The [native link test](tests/end_to_end.rs) links a small C driver against a module object on macOS
and Linux. It calls a void function and checks that an `int64_t` result is 42. It does not test the
Typhon runtime or language entry point.
