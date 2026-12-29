//! Module Representation
//!
//! This module defines the MIR module structure, which represents a compilation unit
//! containing functions, global variables, and type definitions.

use rustc_hash::FxHashMap;

use crate::function::MirFunction;
use crate::instr::{MirConst, ValueId};
use crate::types::{MirType, TypeId};

/// Method information for classes
#[derive(Debug, Clone)]
pub struct MethodInfo {
    /// Mangled function name in the module (e.g. `ClassName__method_name`)
    pub function_name: String,
    /// Whether this is a class method
    pub is_class_method: bool,
    /// Whether this is a private method (underscore-prefixed)
    pub is_private: bool,
    /// Whether this is a static method
    pub is_static: bool,
    /// Method name (e.g. `method_name`)
    pub name: String,
    /// Slot index for vtable dispatch
    pub slot_index: usize,
}

/// Type field
#[derive(Debug, Clone)]
pub struct MirField {
    pub name: String,
    pub offset: usize,
    pub ty: MirType,
}

/// Global variable
#[derive(Debug, Clone)]
pub struct MirGlobal {
    pub initializer: Option<MirConst>,
    pub mutable: bool,
    pub name: String,
    pub ty: MirType,
}

/// MIR module (compilation unit)
#[derive(Debug, Clone)]
pub struct MirModule {
    /// Functions
    pub functions: Vec<MirFunction>,
    /// Global variables
    pub globals: Vec<MirGlobal>,
    /// Module name
    pub name: String,
    /// Type definitions
    pub types: Vec<MirTypeDef>,
    /// Value-to-name mapping for function resolution during optimization
    pub value_names: FxHashMap<ValueId, String>,
}

impl MirModule {
    /// Get the name associated with a value ID, if any
    #[must_use]
    pub fn get_value_name(&self, value_id: ValueId) -> Option<&str> {
        self.value_names.get(&value_id).map(String::as_str)
    }

    /// Set the name for a value ID
    pub fn set_value_name(&mut self, value_id: ValueId, name: String) {
        self.value_names.insert(value_id, name);
    }
}

/// Type definition (class)
#[derive(Debug, Clone)]
pub struct MirTypeDef {
    /// Base classes (in MRO order)
    pub base_classes: Vec<TypeId>,
    /// Constructor method name (`__new__`)
    pub constructor: Option<String>,
    /// Destructor method name (`__del__`)
    pub destructor: Option<String>,
    /// Instance fields
    pub fields: Vec<MirField>,
    /// Initializer method name (`__init__`)
    pub initializer: Option<String>,
    /// Whether this is an abstract class
    pub is_abstract: bool,
    /// Methods (including special methods)
    pub methods: Vec<MethodInfo>,
    /// Class name
    pub name: String,
    /// Unique type identifier
    pub type_id: TypeId,
}
