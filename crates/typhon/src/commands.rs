//! Command implementations for the Typhon CLI

mod build;
mod check;
mod diagnostics;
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

#[expect(
    clippy::redundant_pub_crate,
    reason = "Command handlers remain crate-visible behind private implementation modules."
)]
pub(crate) use {
    build::execute as build,
    check::execute as check,
    doc::execute as doc,
    fmt::execute as fmt,
    init::execute as init,
    lint::execute as lint,
    new::execute as new,
    repl::execute as repl,
    run::execute as run,
    test::execute as test,
    version::execute as version,
    watch::execute as watch,
};
