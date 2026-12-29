//! Built-in functions and types for the Typhon language.

use std::fmt::Arguments;
use std::io::{self, Write as _};

use crate::errors::RuntimeError;
use crate::object::Value;

/// Implementation of the built-in len function.
///
/// ## Errors
///
/// Returns an error unless exactly one string, list, or dictionary is supplied.
pub fn len(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::generic(format!(
            "len() takes exactly 1 argument ({} given)",
            args.len()
        )));
    }

    match &args[0] {
        Value::String(s) => Ok(Value::Int((s.len() as u64).cast_signed())),
        Value::List(l) => Ok(Value::Int((l.borrow().len() as u64).cast_signed())),
        Value::Dict(d) => Ok(Value::Int((d.borrow().len() as u64).cast_signed())),
        _ => Err(RuntimeError::type_error(
            "str, list, or dict",
            args[0].get_type().to_string(),
            String::from("Object has no len()"),
        )),
    }
}

/// Implementation of the built-in print function.
///
/// ## Errors
///
/// This function currently always returns `Ok(Value::None)`.
///
/// ## Panics
///
/// Panics if writing to stdout fails, matching Rust's print macros.
#[expect(
    clippy::unnecessary_wraps,
    reason = "Keep the same callable signature as the other builtins; stdout errors currently panic."
)]
pub fn print(args: &[Value]) -> Result<Value, RuntimeError> {
    for (i, arg) in args.iter().enumerate() {
        if i > 0 {
            write_stdout(format_args!(" "));
        }

        write_stdout(format_args!("{arg}"));
    }

    write_stdout(format_args!("\n"));

    Ok(Value::None)
}

/// Implementation of the built-in bool function.
///
/// ## Errors
///
/// Returns an error unless exactly one argument is supplied.
pub fn to_bool(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::generic(format!(
            "bool() takes exactly 1 argument ({} given)",
            args.len()
        )));
    }

    let is_truthy = match &args[0] {
        Value::Int(i) => *i != 0,
        Value::Float(f) => *f != 0.0,
        Value::Bool(b) => *b,
        Value::String(s) => !s.is_empty(),
        Value::List(l) => !l.borrow().is_empty(),
        Value::Dict(d) => !d.borrow().is_empty(),
        Value::None => false,
        _ => true, // Other objects are truthy
    };

    Ok(Value::Bool(is_truthy))
}

/// Implementation of the built-in float function.
///
/// ## Errors
///
/// Returns an error for incorrect arity, unsupported types, or invalid numeric strings.
pub fn to_float(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::generic(format!(
            "float() takes exactly 1 argument ({} given)",
            args.len()
        )));
    }

    match &args[0] {
        #[expect(
            clippy::cast_precision_loss,
            reason = "Preserve the runtime's i64-to-f64 rounding semantics."
        )]
        Value::Int(i) => Ok(Value::Float(*i as f64)),
        Value::Float(f) => Ok(Value::Float(*f)),
        Value::String(s) => s
            .parse::<f64>()
            .map(Value::Float)
            .map_err(|_| RuntimeError::value_error(format!("Invalid literal for float(): '{s}'"))),
        Value::Bool(b) => Ok(Value::Float(if *b { 1.0 } else { 0.0 })),
        _ => Err(RuntimeError::type_error(
            "int, float, str, or bool",
            args[0].get_type().to_string(),
            String::from("Cannot convert to float"),
        )),
    }
}

/// Implementation of the built-in int function.
///
/// ## Errors
///
/// Returns an error for incorrect arity, unsupported types, or invalid integer strings.
pub fn to_int(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::generic(format!(
            "int() takes exactly 1 argument ({} given)",
            args.len()
        )));
    }

    match &args[0] {
        Value::Int(i) => Ok(Value::Int(*i)),
        #[expect(
            clippy::cast_possible_truncation,
            reason = "Preserve Rust's saturating, truncating f64-to-i64 conversion, including NaN."
        )]
        Value::Float(f) => Ok(Value::Int(*f as i64)),
        Value::String(s) => s
            .parse::<i64>()
            .map(Value::Int)
            .map_err(|_| RuntimeError::value_error(format!("Invalid literal for int(): '{s}'"))),
        Value::Bool(b) => Ok(Value::Int(i64::from(*b))),
        _ => Err(RuntimeError::type_error(
            "int, float, str, or bool",
            args[0].get_type().to_string(),
            String::from("Cannot convert to int"),
        )),
    }
}

/// Implementation of the built-in str function.
///
/// ## Errors
///
/// Returns an error unless exactly one argument is supplied.
pub fn to_string(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::generic(format!(
            "str() takes exactly 1 argument ({} given)",
            args.len()
        )));
    }

    Ok(Value::String(args[0].to_string()))
}

/// Implementation of the built-in type function.
///
/// ## Errors
///
/// Returns an error unless exactly one argument is supplied.
pub fn type_of(args: &[Value]) -> Result<Value, RuntimeError> {
    if args.len() != 1 {
        return Err(RuntimeError::generic(format!(
            "type() takes exactly 1 argument ({} given)",
            args.len()
        )));
    }

    Ok(Value::String(args[0].get_type().to_string()))
}

fn write_stdout(arguments: Arguments<'_>) {
    // Keep each former print invocation as a separate stdout write, including its
    // panic-on-I/O-error behavior, rather than redirecting language output to a logger.
    io::stdout()
        .write_fmt(arguments)
        .unwrap_or_else(|error| panic!("failed printing to stdout: {error}"));
}
