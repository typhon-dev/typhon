//! Target configuration for native code generation.

use inkwell::OptimizationLevel;

/// Target configuration for code generation.
#[derive(Debug, Clone)]
pub struct Target {
    /// CPU name (e.g., "generic", "haswell").
    pub cpu: String,
    /// CPU features (e.g., "+avx2,+fma").
    pub features: String,
    /// Additional linker arguments.
    pub linker_args: Vec<String>,
    /// Optimization level (None, Less, Default, Aggressive).
    pub opt_level: OptimizationLevel,
    /// Target triple (e.g., "x86_64-unknown-linux-gnu").
    /// If None, uses the native target.
    pub triple: Option<String>,
}

impl Default for Target {
    fn default() -> Self {
        Self {
            cpu: "generic".to_string(),
            features: String::new(),
            linker_args: vec![],
            opt_level: OptimizationLevel::Default,
            triple: None,
        }
    }
}
