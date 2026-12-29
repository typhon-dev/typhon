//! Virtual Machine for executing Typhon bytecode.

use std::collections::HashMap;
use std::rc::Rc;

use crate::errors::{self, RuntimeError};
use crate::memory::MemoryManager;
use crate::object::{Function, Value};

/// Bytecode operation codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum OpCode {
    /// Load a constant from the constant table.
    LoadConst = 0x01,
    /// Store a value in a local variable.
    StoreLocal = 0x02,
    /// Load a local variable.
    LoadLocal = 0x03,
    /// Binary addition.
    Add = 0x04,
    /// Binary subtraction.
    Sub = 0x05,
    /// Binary multiplication.
    Mul = 0x06,
    /// Binary division.
    Div = 0x07,
    /// Compare equal.
    Equal = 0x08,
    /// Compare not equal.
    NotEqual = 0x09,
    /// Jump to another position.
    Jump = 0x0A,
    /// Jump if the top of the stack is true.
    JumpIfTrue = 0x0B,
    /// Jump if the top of the stack is false.
    JumpIfFalse = 0x0C,
    /// Call a function.
    Call = 0x0D,
    /// Return from a function.
    Return = 0x0E,
    /// Create a list.
    BuildList = 0x0F,
    /// Create a dictionary.
    BuildDict = 0x10,
    /// Pop the top of the stack.
    Pop = 0x11,
    /// End of bytecode.
    End = 0xFF,
}

/// A frame in the call stack.
#[derive(Debug)]
struct Frame {
    /// Base pointer.
    #[expect(dead_code, reason = "Retain call-frame state until bytecode execution uses it.")]
    bp: usize,
    /// Function being executed.
    #[expect(dead_code, reason = "Retain call-frame state until bytecode execution uses it.")]
    function: Rc<Function>,
    /// Instruction pointer.
    #[expect(dead_code, reason = "Retain call-frame state until bytecode execution uses it.")]
    ip: usize,
}

/// The Typhon virtual machine.
#[derive(Debug)]
pub struct VM {
    /// Call stack of frames.
    #[expect(dead_code, reason = "Retain the VM call stack until bytecode execution uses it.")]
    frames: Vec<Frame>,
    /// Global variables.
    #[expect(dead_code, reason = "Retain VM globals until bytecode execution uses them.")]
    globals: HashMap<String, Value>,
    /// Memory manager.
    memory: MemoryManager,
    /// Stack of values.
    stack: Vec<Value>,
}

impl VM {
    /// Create a new VM.
    #[must_use]
    pub fn new() -> Self {
        Self {
            frames: vec![],
            globals: HashMap::new(),
            memory: MemoryManager::new(),
            stack: vec![],
        }
    }

    /// Call a function.
    ///
    /// ## Errors
    ///
    /// Function execution currently always returns `Ok(Value::None)`.
    #[expect(
        clippy::needless_pass_by_ref_mut,
        clippy::unused_self,
        clippy::unnecessary_wraps,
        reason = "Function calls will mutate the call stack and propagate runtime errors."
    )]
    pub fn call_function(
        &mut self,
        _function: Rc<Function>,
        _args: Vec<Value>,
    ) -> Result<Value, RuntimeError> {
        // TODO: This is a placeholder implementation
        Ok(Value::None)
    }

    /// Run the garbage collector.
    pub const fn collect_garbage(&mut self) {
        self.memory.collect_garbage();
    }

    /// Execute bytecode.
    ///
    /// ## Errors
    ///
    /// Bytecode execution currently always returns `Ok(Value::None)`.
    #[expect(
        clippy::needless_pass_by_ref_mut,
        clippy::unused_self,
        clippy::unnecessary_wraps,
        reason = "Bytecode execution will mutate VM state and propagate runtime errors."
    )]
    pub const fn execute(&mut self, _code: &[u8]) -> Result<Value, RuntimeError> {
        // TODO: This is a simplified placeholder implementation; need to parse and execute the
        // bytecode
        Ok(Value::None)
    }

    /// Pop a value from the stack.
    ///
    /// ## Errors
    ///
    /// Returns an error if the stack is empty.
    pub fn pop(&mut self) -> Result<Value, RuntimeError> {
        self.stack.pop().ok_or_else(|| RuntimeError::generic("Stack underflow"))
    }

    /// Push a value onto the stack.
    pub fn push(&mut self, value: Value) {
        self.stack.push(value);
    }
}

impl Default for VM {
    fn default() -> Self {
        Self::new()
    }
}

/// Execute bytecode in the VM.
///
/// ## Errors
///
/// This entry point does not currently return an error.
///
/// ## Panics
///
/// Panics because standalone bytecode execution is not implemented.
pub fn execute(_bytecode: &[u8]) -> errors::Result<()> {
    todo!("Implement bytecode execution")
}
