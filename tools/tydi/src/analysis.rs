//! Select and check immutable Rust inputs without building any analyzed package.

use std::fs;
use std::path::{Path, PathBuf};

use rayon::prelude::*;
use serde_json as _;

use crate::config::Config;
use crate::report::{Report, Source};
use crate::rules::{self, Domain};
use crate::workspace;

/// Select inputs and reporting policy for one read-only pass.
#[derive(Debug, Clone, Copy, Default)]
pub struct Request<'input> {
    /// Fail for advisories without changing their severity.
    pub deny_warnings: bool,
    /// Select formatting instead of linting. Both modes report syntax errors.
    pub domain: Domain,
    /// Enabled rule IDs, or an empty slice for all applicable rules.
    pub ids: &'input [String],
    /// Cargo package names. Mutually exclusive with paths.
    pub packages: &'input [String],
    /// Paths relative to the working directory.
    pub paths: &'input [PathBuf],
    /// Generate manual formatting previews, not machine-applicable edits.
    pub preview: bool,
}

/// Resolve a workspace and check a set of paths or Cargo packages.
///
/// # Errors
/// Returns a selection, configuration or workspace error before scanning.
pub fn analyze(current: &Path, request: Request<'_>) -> Result<Report, String> {
    let Request { paths, packages, ids, domain, deny_warnings, preview } = request;

    if !paths.is_empty() && !packages.is_empty() {
        return Err("choose paths or packages, not both".into());
    }

    let base = workspace::find_root(current)?;
    let mut config = Config::load(&base)?;

    config.select(ids, domain)?;

    let files = workspace::discover(&base, current, paths, packages)?;

    let reports = files
        .par_iter()
        .map(|file| {
            let text = match fs::read_to_string(base.join(file)) {
                Ok(text) => text,
                Err(error) => return Report::failure(format!("{file}: {error}")),
            };

            let mut source = Source::new(file, &text, &config);

            rules::analyze(&mut source, domain);

            source.finish(preview)
        })
        .collect();

    Ok(Report::merge(reports, deny_warnings))
}
