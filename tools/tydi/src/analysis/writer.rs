//! Commit validated candidates in path order, assuming exclusive access during replacement.

use std::io::Write as _;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;
use std::{fs, io, path};

use super::edits::Candidate;
use crate::report::Report;

pub(super) struct Change {
    pub(super) candidate: Candidate,
    pub(super) metadata: fs::Metadata,
    pub(super) original: String,
}

impl Change {
    fn replace(&self, path: &path::Path) -> io::Result<()> {
        let parent = path.parent().ok_or_else(|| io::Error::other("missing parent"))?;

        self.verify(path)?;

        let mut file = tempfile::NamedTempFile::new_in(parent)?;

        file.write_all(self.candidate.text.as_bytes())?;
        file.as_file().set_permissions(self.metadata.permissions())?;
        file.as_file().sync_all()?;
        self.verify(path)?;
        file.persist(path).map_err(|e| e.error)?;

        Ok(())
    }

    fn verify(&self, path: &path::Path) -> io::Result<()> {
        check_path(path)?;

        let current = fs::symlink_metadata(path)?;

        if !current.is_file()
            || current.permissions().readonly()
            || !same_file(&self.metadata, &current)
        {
            return Err(io::Error::other(
                "refusing a changed, linked, read-only or unsupported file",
            ));
        }

        if fs::read(path)? != self.original.as_bytes() {
            return Err(io::Error::other("contents changed during formatting"));
        }

        Ok(())
    }
}

pub(super) fn apply(
    root: &path::Path,
    files: &[String],
    changes: Vec<Option<Change>>,
    reports: &mut Vec<Report>,
) {
    if reports.iter().any(Report::blocked) {
        return;
    }

    for (index, (file, change)) in files.iter().zip(changes).enumerate() {
        let Some(change) = change else { continue };

        if let Err(error) = change.replace(&root.join(file)) {
            reports.push(Report::failure(format!("{file}: {error}")));

            break;
        }

        let mut report = change.candidate.report;

        report.applied(file.clone(), &reports[index]);
        reports[index] = report;
    }
}

pub(super) fn check_path(path: &path::Path) -> io::Result<()> {
    for component in path.ancestors() {
        if fs::symlink_metadata(component)?.is_symlink() {
            return Err(io::Error::other("refusing to format through a symbolic link"));
        }
    }

    Ok(())
}

#[cfg(unix)]
fn same_file(original: &fs::Metadata, current: &fs::Metadata) -> bool {
    original.dev() == current.dev()
        && original.ino() == current.ino()
        && original.nlink() == 1
        && current.nlink() == 1
        && original.mode() == current.mode()
        && current.mode() & 0o7000 == 0
}

#[cfg(not(unix))]
fn same_file(_: &fs::Metadata, _: &fs::Metadata) -> bool {
    false
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;

    use super::{Candidate, Change, Report};

    #[test]
    fn changed_contents_or_identity_abort_replacement() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("input.rs");
        let original = "fn a() {}\nfn b() {}\n".to_owned();

        fs::write(&file, &original).unwrap();

        let change = Change {
            metadata: file.metadata().unwrap(),
            original,
            candidate: Candidate {
                text: "fn a() {}\n\nfn b() {}\n".into(),
                report: Report::default(),
            },
        };

        fs::write(&file, "newer").unwrap();

        assert!(change.replace(&file).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "newer");

        fs::rename(&file, dir.path().join("previous.rs")).unwrap();
        fs::write(&file, &change.original).unwrap();

        assert!(change.replace(&file).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), change.original);
    }
}
