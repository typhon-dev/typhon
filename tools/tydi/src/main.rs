//! Command-line entry point for the read-only Typhon policy checker.

use std::io::Write as _;
use std::{env, io, path, process};

use clap::{Args, Parser, Subcommand, ValueEnum};
#[cfg(test)]
#[rustfmt::skip]
use {criterion as _, insta as _, proptest as _, tempfile as _};
use tydi::config::Config;
use tydi::report::{Diagnostics, Report};
use tydi::rules::Domain;
use tydi::{analysis, workspace};

// Keep dependency markers together rather than interleaving them with named imports.
#[rustfmt::skip]
use {
    annotate_snippets as _,
    cargo_metadata as _,
    ra_ap_syntax as _,
    rayon as _,
    serde as _,
    similar as _,
    toml as _,
    toml_edit as _,
    walkdir as _,
};

#[derive(Debug, Subcommand)]
enum Action {
    /// Inspect or validate workspace policy.
    #[command(subcommand)]
    Config(Configuration),
    /// Show an individual category.rule and its effective configuration.
    Explain { rule: String },
    /// Check formatting without writing files.
    Fmt {
        /// Report differences without modifying files.
        #[arg(long, required = true)]
        check: bool,
        /// Include a manual spacing preview in short or JSON output.
        #[arg(long)]
        diff: bool,
        #[command(flatten)]
        selection: Selection,
    },
    /// Check source policy, excluding formatting.
    Lint(Selection),
}

#[derive(Clone, Copy, Debug, Default, ValueEnum)]
enum Color {
    Always,
    #[default]
    Auto,
    Never,
}

impl Color {
    fn enabled(self, stream: &impl io::IsTerminal) -> bool {
        match self {
            Self::Always => true,
            Self::Auto => {
                stream.is_terminal()
                    && env::var_os("NO_COLOR").is_none_or(|value| value.is_empty())
                    && env::var_os("TERM").is_none_or(|value| value != "dumb")
            }
            Self::Never => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Subcommand)]
enum Configuration {
    /// Print resolved TOML.
    Show,
    /// Validate without inspecting Rust source.
    Validate,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
enum Format {
    #[default]
    Human,
    Json,
    Short,
}

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    action: Action,
}

#[derive(Debug, Args)]
struct Selection {
    /// Control terminal colors independently for diagnostics and differences.
    #[arg(long, value_enum, default_value_t = Color::Auto)]
    color: Color,
    /// Also fail for advisory findings.
    #[arg(long)]
    deny_warnings: bool,
    #[arg(short = 'm', long = "message-format", value_enum, default_value_t = Format::Human)]
    format: Format,
    /// Select a member package (repeatable).
    #[arg(short, long = "package", conflicts_with_all = ["paths", "workspace"])]
    packages: Vec<String>,
    /// Source files or directories, relative to the current directory.
    paths: Vec<path::PathBuf>,
    /// Select an enabled category.rule (repeatable).
    #[arg(long = "rule")]
    rules: Vec<String>,
    /// Check all workspace members (default).
    #[arg(long, conflicts_with = "paths")]
    workspace: bool,
}

fn main() -> process::ExitCode {
    let cli = Cli::parse();

    match run(cli.action) {
        Ok(code) => code.into(),
        Err(error) => {
            drop(writeln!(io::stderr().lock(), "tydi: {error}"));

            process::ExitCode::from(2)
        }
    }
}

fn run(action: Action) -> Result<u8, String> {
    let current = env::current_dir().map_err(|e| e.to_string())?;
    let mut out = io::stdout().lock();

    let (selection, domain, preview) = match action {
        Action::Lint(options) => (options, Domain::Lint, false),
        Action::Fmt { selection, diff, .. } => {
            let preview = diff || selection.format == Format::Human;

            (selection, Domain::Format, preview)
        }
        Action::Config(command) => {
            let root = workspace::find_root(&current)?;
            let config = Config::load(&root)?;

            config.validate_workspace(&root)?;

            if matches!(command, Configuration::Show) {
                write!(out, "{}", config.show()?).map_err(|e| e.to_string())?;
            }

            return Ok(0);
        }
        Action::Explain { rule } => {
            let config = Config::load(&workspace::find_root(&current)?)?;

            writeln!(out, "{}", config.explain(&rule)?).map_err(|e| e.to_string())?;

            return Ok(0);
        }
    };

    let request = analysis::Request {
        paths: &selection.paths,
        packages: &selection.packages,
        ids: &selection.rules,
        domain,
        deny_warnings: selection.deny_warnings,
        preview,
    };

    let report = analysis::analyze(&current, request).unwrap_or_else(Report::failure);

    if selection.format == Format::Json {
        writeln!(out, "{}", serde_json::to_string(&report).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    } else {
        let mode = match selection.format {
            Format::Short => Diagnostics::Short,
            _ if domain == Domain::Format => Diagnostics::Diff,
            _ => Diagnostics::Human,
        };

        let mut err = io::stderr().lock();
        let stderr_color = selection.color.enabled(&err);

        report.diagnostics(&mut err, mode, stderr_color).map_err(|e| e.to_string())?;

        if preview && report.exit_code != 2 {
            let stdout_color = selection.color.enabled(&out);

            report
                .diffs(&mut out, &workspace::find_root(&current)?, stdout_color)
                .map_err(|e| e.to_string())?;
        }
    }

    Ok(report.exit_code)
}
