//! MIR Type System
//!
//! This module defines the type system for Typhon's Mid-level Intermediate Representation.
//! Types are used throughout MIR for validation and optimization.

use std::fmt;

/// Type ID from semantic analysis
pub type TypeID = usize;

/// Type representation in MIR
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MIRType {
    /// Boolean type
    Bool,
    /// Closure type (function + environment)
    Closure { params: Vec<Self>, return_type: Box<Self>, captured: Vec<Self> },
    /// Dict type
    Dict { key: Box<Self>, value: Box<Self> },
    /// Float type (f64)
    Float,
    /// Function type
    Function { params: Vec<Self>, return_type: Box<Self> },
    /// Integer type (arbitrary precision)
    Int,
    /// List type
    List(Box<Self>),
    /// None type
    None,
    /// Boxed Python object (runtime-typed)
    Object {
        /// Type ID from semantic analysis (None = unknown/dynamic)
        type_id: Option<TypeID>,
    },
    /// Reference to a value (for mutability)
    Ref(Box<Self>),
    /// String type (UTF-8)
    Str,
    /// Tuple type
    Tuple(Vec<Self>),
    /// Void type (no value)
    Void,
}

impl fmt::Display for MIRType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool => write!(formatter, "Bool"),
            Self::Closure { params, return_type, captured } => {
                write!(
                    formatter,
                    "Closure<[{}]>({}) -> {return_type}>",
                    captured.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "),
                    params.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
                )
            }
            Self::Dict { key, value } => write!(formatter, "Dict<{key}, {value}>"),
            Self::Float => write!(formatter, "Float"),
            Self::Function { params, return_type } => {
                write!(
                    formatter,
                    "({}) -> {return_type}",
                    params.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
                )
            }
            Self::Int => write!(formatter, "Int"),
            Self::List(elem) => write!(formatter, "List<{elem}>"),
            Self::None => write!(formatter, "None"),
            Self::Object { type_id } => {
                if let Some(id) = type_id {
                    write!(formatter, "Object({id})")
                } else {
                    write!(formatter, "Object")
                }
            }
            Self::Ref(inner) => write!(formatter, "Ref<{inner}>"),
            Self::Str => write!(formatter, "Str"),
            Self::Tuple(types) => {
                write!(
                    formatter,
                    "({})",
                    types.iter().map(ToString::to_string).collect::<Vec<_>>().join(", ")
                )
            }
            Self::Void => write!(formatter, "Void"),
        }
    }
}
