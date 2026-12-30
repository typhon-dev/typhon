//! Error handling functionality for the Typhon language.

use std::error::Error as StdError;
use std::fmt;
use std::result::Result as StdResult;

/// Different kinds of errors that can occur in Typhon programs.
#[derive(Debug, Clone, Copy)]
pub enum ErrorKind {
    /// A custom error type.
    Custom,
    /// An index error (e.g. `out of bounds`).
    Index = 2,
    /// An error related to I/O operations.
    Io = 1,
    /// A key error (e.g. `missing dictionary key`).
    Key = 3,
    /// An error that occurs during runtime.
    Runtime,
    /// An error related to type checking.
    Type,
    /// A value error (e.g. `invalid argument`).
    Value,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Custom => "Custom",
            Self::Index => "Index",
            Self::Io => "IO",
            Self::Key => "Key",
            Self::Runtime => "Runtime",
            Self::Type => "Type",
            Self::Value => "Value",
        })
    }
}

/// A custom error type for Typhon programs.
#[derive(Debug)]
pub struct Error {
    kind: ErrorKind,
    message: String,
}

impl Error {
    /// Create a new custom error with the given message.
    pub fn custom(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Custom, message: message.into() }
    }

    /// Create a new index error with the given message.
    pub fn index(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Index, message: message.into() }
    }

    /// Create a new I/O error with the given message.
    pub fn io(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Io, message: message.into() }
    }

    /// Create a new key error with the given message.
    pub fn key(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Key, message: message.into() }
    }

    /// Create a new runtime error with the given message.
    pub fn runtime(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Runtime, message: message.into() }
    }

    /// Create a new type error with the given message.
    pub fn type_error(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Type, message: message.into() }
    }

    /// Create a new value error with the given message.
    pub fn value(message: impl Into<String>) -> Self {
        Self { kind: ErrorKind::Value, message: message.into() }
    }

    /// Get the error kind.
    #[must_use]
    pub const fn kind(&self) -> &ErrorKind {
        &self.kind
    }

    /// Get the error message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.kind, self.message)
    }
}

impl StdError for Error {}

/// Result type for standard-library operations.
pub type Result<T> = StdResult<T, Box<dyn StdError>>;

#[cfg(test)]
mod tests {
    use super::Error;

    #[test]
    fn preserves_error_categories() {
        assert_eq!(Error::custom("message").to_string(), "Custom: message");
        assert_eq!(Error::index("bounds").to_string(), "Index: bounds");
        assert_eq!(Error::io("disk").to_string(), "IO: disk");
        assert_eq!(Error::key("name").to_string(), "Key: name");
        assert_eq!(Error::runtime("failure").to_string(), "Runtime: failure");
        assert_eq!(Error::type_error("type").to_string(), "Type: type");
        assert_eq!(Error::value("value").to_string(), "Value: value");
    }
}
