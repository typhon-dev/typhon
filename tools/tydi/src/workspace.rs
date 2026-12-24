//! Resolve member targets only for workspace or package runs. Explicit paths need no Cargo process.

use std::{collections, fs, path};

use cargo_metadata::{Metadata, MetadataCommand};
use walkdir::WalkDir;

fn collect(
    root: &path::Path,
    base: &path::Path,
    files: &mut collections::BTreeSet<String>,
) -> Result<bool, String> {
    if !base.starts_with(root) || (base.is_file() && !rust_file(base)) {
        return Err(format!("unsupported source path {}", base.display()));
    }

    let mut found = false;

    for item in WalkDir::new(base)
        .follow_root_links(false)
        .into_iter()
        .filter_entry(|e| !excluded(root, e.path()))
    {
        let entry = item.map_err(|e| e.to_string())?;

        if entry.file_type().is_file() && rust_file(entry.path()) {
            let relative = entry.path().strip_prefix(root).map_err(|e| e.to_string())?;
            let name = relative.to_str().ok_or("non-UTF-8 source path")?;

            found = true;
            files.insert(name.replace(path::MAIN_SEPARATOR_STR, "/"));
        }
    }

    Ok(found)
}

fn collect_members(
    data: &Metadata,
    root: &path::Path,
    packages: &[String],
    files: &mut collections::BTreeSet<String>,
) -> Result<(), String> {
    let members = data.workspace_packages();

    for name in packages {
        if !members.iter().any(|p| p.name.as_str() == name) {
            return Err(format!("unknown package {name}"));
        }
    }

    for member in members {
        if !packages.is_empty() && !packages.iter().any(|name| name == member.name.as_str()) {
            continue;
        }

        let dir = member.manifest_path.parent().ok_or("missing member directory")?.as_std_path();

        for child in ["src", "examples", "benches", "tests"] {
            let base = dir.join(child);

            if base.is_dir() {
                collect(root, &base, files)?;
            }
        }

        for target in &member.targets {
            collect(root, target.src_path.as_std_path(), files)?;
        }
    }

    Ok(())
}

pub(crate) fn discover(
    data: Option<&Metadata>,
    root: &path::Path,
    current: &path::Path,
    paths: &[path::PathBuf],
    packages: &[String],
) -> Result<Vec<String>, String> {
    let mut files = collections::BTreeSet::new();

    if paths.is_empty() {
        collect_members(data.ok_or("missing workspace metadata")?, root, packages, &mut files)?;
    } else {
        for path in paths {
            let input = current.join(path);
            let input = input.canonicalize().map_err(|e| format!("{}: {e}", path.display()))?;

            if !input.starts_with(root) || excluded(root, &input) {
                return Err(format!("unsupported input {}", path.display()));
            }

            if !collect(root, &input, &mut files)? {
                return Err(format!("no Rust inputs in {}", path.display()));
            }
        }
    }

    if files.is_empty() {
        return Err("no Rust inputs selected".into());
    }

    Ok(files.into_iter().collect())
}

fn excluded(root: &path::Path, path: &path::Path) -> bool {
    let Ok(relative) = path.strip_prefix(root) else { return true };

    if relative.ancestors().any(|dir| dir.ends_with("tests/fixtures/data")) {
        return true;
    }

    relative.iter().any(|part| {
        part.to_str().is_some_and(|s| {
            s.starts_with('.') || matches!(s, "target" | "vendor" | "generated" | "node_modules")
        })
    })
}

/// Locate the enclosing Cargo workspace without executing Cargo.
///
/// # Errors
/// Returns an error if no workspace is found or a manifest cannot be read.
pub fn find_root(current: &path::Path) -> Result<path::PathBuf, String> {
    for dir in current.ancestors() {
        let path = dir.join("Cargo.toml");

        if path.is_file() {
            let manifest = fs::read_to_string(path).map_err(|e| e.to_string())?;

            let table: toml::Table =
                toml::from_str(&manifest).map_err(|e| format!("Cargo.toml: {e}"))?;

            if table.contains_key("workspace") {
                return Ok(dir.to_path_buf());
            }
        }
    }

    Err("run tydi within the Typhon Cargo workspace".into())
}

pub(crate) fn metadata(root: &path::Path) -> Result<Metadata, String> {
    MetadataCommand::new()
        .current_dir(root)
        .no_deps()
        .other_options(vec!["--locked".into(), "--offline".into()])
        .exec()
        .map_err(|e| format!("workspace metadata: {e}"))
}

fn rust_file(path: &path::Path) -> bool {
    path.extension().is_some_and(|extension| extension == "rs")
}
