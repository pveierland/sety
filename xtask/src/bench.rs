//! Measure downstream compilation separately from dependency builds.
mod build;
mod declarations;
mod incremental;
mod report;
mod runtime;

use crate::compiler::{self, FEATURES};
use anyhow::Result;
use clap::{Args, Subcommand};
use std::{num::NonZeroUsize, path::PathBuf, time::Duration};

#[derive(Subcommand)]
pub enum Benchmark {
    /// Collect all measurements and a Markdown summary in target/benchmarks.
    Report {
        /// Samples per timed workload.
        #[arg(long, default_value = "3")]
        samples: NonZeroUsize,
    },

    /// Clean Cargo checks including host dependencies (Unix).
    Build {
        /// Workspace to compare with the current version.
        #[arg(long)]
        baseline: Option<PathBuf>,

        #[arg(long, default_value = "5")]
        samples: NonZeroUsize,

        /// Cargo jobs per build. Use one for serial comparisons.
        #[arg(long, default_value = "1")]
        jobs: NonZeroUsize,
    },

    /// Validate and time a downstream client with several related types.
    Consumer {
        #[command(flatten)]
        run: Comparison,

        #[arg(long, default_value = "4")]
        modules: NonZeroUsize,
    },

    /// Measure fixed numeric and string declarations through incremental edits.
    Declarations {
        #[command(flatten)]
        run: Comparison,

        #[arg(long, num_args = 1.., default_values = ["1","10","100","200"])]
        counts: Vec<NonZeroUsize>,

        #[arg(long, num_args = 1.., value_enum)]
        kinds: Vec<declarations::Kind>,
    },

    /// Compare representation and operator profiles (Unix).
    Families {
        #[command(flatten)]
        run: Comparison,

        #[arg(long, default_value = "10")]
        count: NonZeroUsize,
    },

    /// Check balanced and sequential products at the default recursion limit.
    Normalization {
        #[arg(long, default_value = "1")]
        samples: NonZeroUsize,
    },

    /// Compare native workloads, their checksums and executable sizes.
    Runtime {
        #[arg(long, default_value = "5")]
        samples: NonZeroUsize,

        #[arg(long, default_value = "1000000")]
        count: NonZeroUsize,
    },
}

#[derive(Args)]
pub struct Comparison {
    /// Reference libsety.rlib alongside its deps directory.
    #[arg(long)]
    baseline: Option<PathBuf>,

    #[arg(long, default_value = "5")]
    samples: NonZeroUsize,
}

impl Comparison {
    fn libraries(&self) -> Result<Vec<(&'static str, compiler::Library)>> {
        let mut libs = vec![("current", compiler::build(FEATURES, &[])?)];

        if let Some(ref path) = self.baseline {
            libs.push((
                "previous",
                compiler::Library::new(path.canonicalize()?, None),
            ));
        }

        Ok(libs)
    }
}

impl Benchmark {
    pub fn run(self) -> Result<()> {
        match self {
            Self::Report { samples } => report::collect(samples.get()),
            Self::Build {
                baseline,
                samples,
                jobs,
            } => build::cold(baseline.as_deref(), samples.get(), jobs.get()),
            Self::Consumer { run, modules } => incremental::consumer(&run, modules.get()),
            Self::Declarations { run, counts, kinds } => {
                declarations::measure(&run, &counts, &kinds)
            }
            Self::Families { run, count } => build::families(&run, count.get()),
            Self::Normalization { samples } => incremental::normalization(samples.get()),
            Self::Runtime { samples, count } => runtime::measure(samples.get(), count.get()),
        }
    }
}

pub fn smoke() -> Result<()> {
    incremental::normalization(1)?;

    incremental::consumer(
        &Comparison {
            baseline: None,
            samples: NonZeroUsize::MIN,
        },
        1,
    )?;

    runtime::measure(1, 10_000)
}

// Source paths appear in rustc metadata and diagnostics. Preserve the
// eleven-character directory component used by the original measurements.
fn workspace() -> std::io::Result<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix("tmp")
        .rand_bytes(8)
        .tempdir()
}

fn millis(time: Duration) -> f64 {
    (time.as_secs_f64() * 100_000.0).round() / 100.0
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    f64::midpoint(sorted[(sorted.len() - 1) / 2], sorted[mid])
}

// Alternate order to limit bias from changes in host load.
fn order<T>(items: &[T], sample: usize) -> impl Iterator<Item = &T> {
    (0..items.len()).map(move |i| {
        &items[if sample.is_multiple_of(2) {
            i
        } else {
            items.len() - 1 - i
        }]
    })
}

#[test]
fn alternating_samples() {
    assert_eq!(order(&[1, 2], 1).copied().collect::<Vec<_>>(), [2, 1]);
    assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), 2.5);
    assert_eq!(median(&[1.0, 9.0, 6.0]), 6.0);
}
