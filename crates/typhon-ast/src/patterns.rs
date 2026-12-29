//! Pattern matching node types.

mod classes;
mod core;
mod mappings;
mod sequences;
mod statements;

pub use core::{
    AsPattern,
    IdentifierPattern,
    LiteralPattern,
    OrPattern,
    Pattern,
    PatternKind,
    WildcardPattern,
};

pub use classes::{ClassPattern, ClassPatternKeyword};
pub use mappings::{MappingPattern, MappingPatternItem};
pub use sequences::SequencePattern;
pub use statements::{MatchCase, MatchStmt};
