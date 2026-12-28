//! Local developer commands. These are never built by sety or its consumers.
mod assembly;
mod bench;
mod book;
mod catalog;
mod clients;
mod compiler;
mod contracts;
mod packages;
mod selections;
mod wasm;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::num::NonZeroUsize;

/// Sety development tools. Run from the repository root.
#[derive(Parser)]
#[command(name = "cargo xtask", bin_name = "cargo xtask")]
enum Task {
    /// Regenerate the checked-in unit catalog.
    Codegen {
        /// Reject stale output without writing files.
        #[arg(long)]
        check: bool,
    },

    /// Check rendered links, navigation and Rust examples by feature set.
    Book,

    /// Run a specific verification suite.
    #[command(subcommand)]
    Check(Check),

    /// Measure compilation or runtime costs.
    #[command(subcommand)]
    Bench(bench::Benchmark),

    /// Run the pinned Linux verification suites and benchmark smoke tests.
    Ci {
        /// Parallel rustc processes for exhaustive representation checks.
        #[arg(long, default_value = "2")]
        jobs: NonZeroUsize,
    },
}

#[derive(Subcommand)]
enum Check {
    /// Check release metadata and the files Cargo will publish.
    Packages,

    /// Compile all combinations of optional features.
    Features,

    /// Test the no_std core with typenum alone.
    Isolated,

    /// Test downstream APIs, diagnostics, const proofs and the README.
    Clients,

    /// Run the storage client, check allocations in release mode and lint all
    /// targets.
    Storage,

    /// Compare typed operations to native x86-64 Linux assembly.
    Assembly,

    /// Verify type sets, numeric families and their conversions.
    Selections {
        #[arg(long, default_value = "2")]
        jobs: NonZeroUsize,

        /// Sample the first, middle and last selections.
        #[arg(long)]
        smoke: bool,
    },

    /// Execute 32-bit boundary cases in Node and measure code size.
    Wasm,
}

impl Check {
    fn run(self) -> Result<()> {
        match self {
            Self::Packages => packages::check(),
            Self::Features => compiler::features(),
            Self::Isolated => compiler::isolated(),
            Self::Clients => {
                clients::check()?;
                contracts::check()
            }
            Self::Storage => clients::storage(),
            Self::Assembly => assembly::check(),
            Self::Selections { jobs, smoke } => selections::check(jobs.get(), smoke),
            Self::Wasm => wasm::check(),
        }
    }
}

fn main() -> Result<()> {
    match Task::parse() {
        Task::Codegen { check } => catalog::generate(check),
        Task::Book => book::check(),
        Task::Bench(bench) => bench.run(),
        Task::Check(check) => check.run(),
        Task::Ci { jobs } => {
            catalog::generate(true)?;

            for suite in [
                Check::Isolated,
                Check::Clients,
                Check::Assembly,
                Check::Selections { jobs, smoke: false },
                Check::Wasm,
                Check::Storage,
            ] {
                suite.run()?;
            }

            bench::smoke()
        }
    }
}
