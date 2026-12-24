//! Command-line entry point for the read-only Typhon policy checker.

use std::io::Write as _;
use std::{env, io, path, process};

use annotate_snippets as _;
use cargo_metadata as _;
use clap::{Args, Parser, Subcommand, ValueEnum};
use ra_ap_syntax as _;
use rayon as _;
use serde as _;
use similar as _;
#[cfg(test)]
use tempfile as _;
use toml as _;
use tydi::config::Config;
use tydi::report::Report;
use tydi::{analysis, workspace};
use walkdir as _;

#[derive(Debug, Subcommand)]
enum Action {
    /// Check selected source conventions, including formatting.
    Check(Selection),
    /// Inspect or validate workspace policy.
    #[command(subcommand)]
    Config(Configuration),
    /// Show an individual category.rule and its effective configuration.
    Explain { rule: String },
    /// Check formatting without writing files.
    Fmt {
        #[arg(long, required = true)]
        check: bool,
        #[command(flatten)]
        selection: Selection,
    },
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
    /// Also fail for advisory findings.
    #[arg(long)]
    deny_warnings: bool,
    /// Show expected spacing for manual review, without writing.
    #[arg(long)]
    diff: bool,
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
    let formatting = matches!(action, Action::Fmt { .. });
    let mut out = io::stdout().lock();

    let selection = match action {
        Action::Check(options) | Action::Fmt { selection: options, .. } => options,
        Action::Config(command) => {
            let config = Config::load(&workspace::find_root(&current)?)?;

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

    let preview = selection.diff || (formatting && selection.format == Format::Human);

    let request = analysis::Request {
        paths: &selection.paths,
        packages: &selection.packages,
        ids: &selection.rules,
        formatting,
        deny_warnings: selection.deny_warnings,
        preview,
    };

    let report = analysis::check(&current, request).unwrap_or_else(Report::failure);

    if selection.format == Format::Json {
        writeln!(out, "{}", serde_json::to_string(&report).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    } else {
        let diff_only = formatting && selection.format == Format::Human;

        report
            .diagnostics(&mut io::stderr().lock(), selection.format == Format::Short, diff_only)
            .map_err(|e| e.to_string())?;

        if preview {
            report.diffs(&mut out, &workspace::find_root(&current)?).map_err(|e| e.to_string())?;
        }
    }

    Ok(report.exit_code)
}
