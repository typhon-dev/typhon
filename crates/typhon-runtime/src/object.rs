//! Object system for the Typhon runtime.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

/// Type tags for Typhon objects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectType {
    /// Boolean value.
    Bool,
    /// Class value.
    Class,
    /// Dictionary value.
    Dict,
    /// Float value.
    Float,
    /// Function value.
    Function,
    /// Instance of a class.
    Instance,
    /// Integer value.
    Int,
    /// List value.
    List,
    /// None value.
    None,
    /// String value.
    String,
}

impl fmt::Display for ObjectType {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool => write!(formatter, "bool"),
            Self::Class => write!(formatter, "class"),
            Self::Dict => write!(formatter, "dict"),
            Self::Float => write!(formatter, "float"),
            Self::Function => write!(formatter, "function"),
            Self::Instance => write!(formatter, "instance"),
            Self::Int => write!(formatter, "int"),
            Self::List => write!(formatter, "list"),
            Self::None => write!(formatter, "NoneType"),
            Self::String => write!(formatter, "str"),
        }
    }
}

/// A value in the Typhon runtime.
#[derive(Debug, Clone)]
pub enum Value {
    /// Boolean value.
    Bool(bool),
    /// Class value.
    Class(Rc<Class>),
    /// Dictionary value.
    Dict(Rc<RefCell<HashMap<String, Self>>>),
    /// Float value.
    Float(f64),
    /// Function value.
    Function(Rc<Function>),
    /// Instance of a class.
    Instance(Rc<Instance>),
    /// Integer value.
    Int(i64),
    /// List value.
    List(Rc<RefCell<Vec<Self>>>),
    /// None value.
    None,
    /// String value.
    String(String),
}

impl Value {
    /// Get the type of the value.
    #[must_use]
    pub const fn get_type(&self) -> ObjectType {
        match self {
            Self::Bool(_) => ObjectType::Bool,
            Self::Class(_) => ObjectType::Class,
            Self::Dict(_) => ObjectType::Dict,
            Self::Float(_) => ObjectType::Float,
            Self::Function(_) => ObjectType::Function,
            Self::Instance(_) => ObjectType::Instance,
            Self::Int(_) => ObjectType::Int,
            Self::List(_) => ObjectType::List,
            Self::None => ObjectType::None,
            Self::String(_) => ObjectType::String,
        }
    }
}

impl fmt::Display for Value {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bool(b) => write!(formatter, "{b}"),
            Self::Class(class) => write!(formatter, "<class {}>", class.name),
            Self::Dict(d) => {
                let d = d.borrow();
                formatter.write_str("{")?;

                for (index, (key, value)) in d.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(", ")?;
                    }

                    write!(formatter, "{key}: {value}")?;
                }

                formatter.write_str("}")
            }
            Self::Float(fl) => write!(formatter, "{fl}"),
            Self::Function(func) => write!(formatter, "<function {}>", func.name),
            Self::Instance(instance) => write!(formatter, "<{} instance>", instance.class.name),
            Self::Int(i) => write!(formatter, "{i}"),
            Self::List(l) => {
                let l = l.borrow();
                formatter.write_str("[")?;

                for (index, item) in l.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(", ")?;
                    }

                    write!(formatter, "{item}")?;
                }

                formatter.write_str("]")
            }
            Self::None => write!(formatter, "None"),
            Self::String(s) => write!(formatter, "{s}"),
        }
    }
}

/// A function in the Typhon runtime.
#[derive(Debug)]
pub struct Function {
    /// Code of the function.
    pub code: Vec<u8>,
    /// Name of the function.
    pub name: String,
}

/// A class in the Typhon runtime.
#[derive(Debug)]
pub struct Class {
    /// Base classes.
    pub bases: Vec<Rc<Self>>,
    /// Methods of the class.
    pub methods: HashMap<String, Rc<Function>>,
    /// Name of the class.
    pub name: String,
}

/// An instance of a class in the Typhon runtime.
#[derive(Debug)]
pub struct Instance {
    /// Attributes of the instance.
    pub attributes: RefCell<HashMap<String, Value>>,
    /// Class of the instance.
    pub class: Rc<Class>,
}
