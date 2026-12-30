//! Isolate parser cost from in-process workspace policy, discovery and rendering costs.

use std::{hint, path};

use criterion::{Criterion, criterion_group, criterion_main};
use ra_ap_syntax::{Edition, SourceFile};
use tydi::analysis::{self, Request};
use tydi::rules::Domain;
use typhon_macros::unused_deps;

unused_deps![
    annotate_snippets,
    cargo_metadata,
    clap,
    heck,
    insta,
    proptest,
    rayon,
    rstest,
    serde,
    serde_json,
    similar,
    tempfile,
    toml,
    toml_edit,
    walkdir,
];

fn analysis_costs(criterion: &mut Criterion) {
    let root = path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let paths = [path::PathBuf::from("src/analysis/engine.rs")];
    let text = include_str!("../src/analysis/engine.rs");

    criterion.bench_function("parse_engine", |bench| {
        bench.iter(|| SourceFile::parse(hint::black_box(text), Edition::Edition2024));
    });

    for (name, domain) in [("lint_engine", Domain::Lint), ("format_engine", Domain::Format)] {
        let request = Request { paths: &paths, domain, ..Request::default() };

        criterion.bench_function(name, |bench| {
            bench.iter(|| analysis::analyze(root, hint::black_box(request)).unwrap());
        });
    }
}

criterion_group!(benches, analysis_costs);
criterion_main!(benches);
