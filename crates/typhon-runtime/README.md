# typhon-runtime

This crate defines Rust values, builtins, and runtime errors. The separate [C stubs](runtime.c) are
not a working runtime for code emitted by the LLVM backend. Cargo builds the Rust library without
compiling or linking those stubs.

## Rust runtime support

- [`Value`](src/object.rs) represents primitives and reference-counted objects. The
  [builtins](src/builtins.rs) operate on these Rust values, not on LLVM object pointers.
- [`runtime::initialize`](src/runtime.rs) currently succeeds without performing setup.
  [`RefCounter`](src/memory.rs) tracks a count, but `MemoryManager::allocate` returns a null pointer
  and `collect_garbage` does nothing.
- The [virtual machine](src/vm.rs) supports stack operations. `Vm::execute` and `Vm::call_function`
  return `Ok(Value::None)` without executing code. The standalone `vm::execute` function panics.

Run `just test::package --locked typhon-runtime` from the workspace root to test the Rust library.

## Native runtime compatibility

The [LLVM declarations](../typhon-codegen-llvm/src/runtime.rs) and [C definitions](runtime.c)
disagree on the application binary interface (ABI):

| Symbol           | LLVM declaration   | C definition                   |
| ---------------- | ------------------ | ------------------------------ |
| `typhon_int_new` | `i64 → ptr`        | `int64_t → int64_t`            |
| `typhon_add`     | `(ptr, ptr) → ptr` | `(int64_t, int64_t) → int64_t` |
| `typhon_print`   | Not declared       | `int64_t → void`               |

For example, the C constructor returns its integer argument unchanged. Generated code expects a
pointer to a [boxed object](../typhon-codegen-llvm/README.md#object-representation). Resolving the
symbol at link time does not turn that integer into a valid pointer. The C file also lacks
implementations for other declared functions, including `typhon_incref` and `typhon_decref`.

## Local Invariants

This crate owns runtime support needed by generated Typhon programs.

- Keep compiler implementation details out of runtime APIs
- Keep memory-management invariants explicit and documented
- Preserve C ABI boundaries and symbol names expected by generated code
- Coordinate runtime changes that affect generated code with `typhon-codegen-llvm`
- Avoid application-level error erasure in reusable runtime APIs
- Minimize `unsafe` usage and document every unsafe block with `// SAFETY:`
- Treat exported ABI functions as public contracts
- Keep ownership, allocation, reference-counting, and lifetime invariants local and testable
- Do not panic across foreign function interface boundaries

See [compiler stage boundaries](../../docs/architecture/compiler-stage-boundaries.md).
