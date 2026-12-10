//! Command implementations for the Typhon CLI

mod build;
mod check;
mod doc;
mod fmt;
mod init;
mod lint;
mod new;
mod repl;
mod run;
mod test;
mod version;
mod watch;

pub(crate) use build::execute as build;
pub(crate) use check::execute as check;
pub(crate) use doc::execute as doc;
pub(crate) use fmt::execute as fmt;
pub(crate) use init::execute as init;
pub(crate) use lint::execute as lint;
pub(crate) use new::execute as new;
pub(crate) use repl::execute as repl;
pub(crate) use run::execute as run;
pub(crate) use test::execute as test;
pub(crate) use version::execute as version;
pub(crate) use watch::execute as watch;
