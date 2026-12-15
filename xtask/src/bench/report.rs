//! Collect the same measurements as the individual xtask commands.
use super::median;
use crate::compiler::{self, LEVELS, Run};
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    env,
    fs::{self, File},
    io::Write,
    path::Path,
    process::Command,
};

const OUTPUT: &str = "target/benchmarks";

pub(super) fn collect(samples: usize) -> Result<()> {
    let out = Path::new(OUTPUT);
    fs::create_dir_all(out)?;

    // Stage a complete run so a failed benchmark leaves the last report intact.
    let staging = tempfile::tempdir_in(out)?;

    let dir = staging.path();
    let exe = env::current_exe()?;
    let mut environment = File::create(dir.join("environment.txt"))?;

    if let Ok(sha) = env::var("GITHUB_SHA") {
        writeln!(environment, "Revision {sha}")?;
    }

    writeln!(environment, "Samples per workload {samples}")?;

    for cmd in [
        Command::new("rustc").arg("-Vv"),
        compiler::cargo().arg("-V"),
        Command::new("node").arg("--version"),
        Command::new("size").arg("--version"),
        &mut Command::new("lscpu"),
    ] {
        write!(environment, "{}", cmd.read()?)?;
    }

    // Keep each suite's output format and leave diagnostics in the job log.
    let run = |file: &str, args: &[&str]| -> Result<()> {
        eprintln!("cargo xtask {}", args.join(" "));

        Command::new(&exe)
            .args(args)
            .stdout(File::create(dir.join(file))?)
            .run()
    };

    // Populate the Cargo source cache before timing cold builds.
    run("assembly.txt", &["check", "assembly"])?;

    run("wasm.jsonl", &["check", "wasm"])?;
    let count = samples.to_string();

    for jobs in ["1", "4"] {
        run(
            &format!("build-{jobs}.jsonl"),
            &["bench", "build", "--jobs", jobs, "--samples", &count],
        )?;
    }

    for suite in [
        "consumer",
        "families",
        "normalization",
        "runtime",
        "declarations",
    ] {
        let ext = if suite == "families" { "txt" } else { "jsonl" };

        run(
            &format!("{suite}.{ext}"),
            &["bench", suite, "--samples", &count],
        )?;
    }

    summary(dir, samples)?;

    for file in fs::read_dir(dir)? {
        let file = file?;
        fs::rename(file.path(), out.join(file.file_name()))?;
    }

    println!("Benchmark report written to {OUTPUT}/summary.md");
    Ok(())
}

fn rows(dir: &Path, file: &str) -> Result<Vec<Value>> {
    fs::read_to_string(dir.join(file))?
        .lines()
        .map(|line| serde_json::from_str(line).with_context(|| format!("reading {file}")))
        .collect()
}

fn sample_median<'a>(
    rows: impl Iterator<Item = &'a Value>,
    field: &str,
    samples: usize,
) -> Result<f64> {
    let values: Vec<_> = rows
        .map(|row| {
            row.pointer(field)
                .and_then(Value::as_f64)
                .with_context(|| format!("missing measurement {field}"))
        })
        .collect::<Result<_>>()?;

    ensure!(
        samples > 0 && values.len() == samples,
        "expected {samples} measurements for {field}"
    );

    Ok(median(&values))
}

fn summary(dir: &Path, samples: usize) -> Result<()> {
    let mut out = File::create(dir.join("summary.md"))?;
    writeln!(out, "# sety benchmarks\n")?;

    if samples == 1 {
        writeln!(
            out,
            "Each workload ran once. Use repeated samples for comparisons.\n"
        )?;
    } else {
        writeln!(
            out,
            "Timings are medians of {samples} samples. Compare runs on similar hardware with the same toolchain.\n"
        )?;
    }

    writeln!(
        out,
        "## Compilation\n\n| Workload | Wall time (ms) |\n| --- | ---: |"
    )?;

    for jobs in [1, 4] {
        let build = rows(dir, &format!("build-{jobs}.jsonl"))?;
        let ms = sample_median(build.iter(), "/wall_ms", samples)?;
        writeln!(out, "| Cold `cargo check --jobs {jobs}` | {ms:.2} |")?;
    }

    let consumer = rows(dir, "consumer.jsonl")?;

    let totals = consumer
        .iter()
        .find(|r| r["medians"] == "current")
        .context("missing consumer medians")?;

    for (label, key) in [
        ("Clean downstream check", "clean"),
        ("Populate incremental cache", "warm"),
        ("Edit a method body", "body"),
        ("Edit a declaration", "declaration"),
    ] {
        let ms = totals[key].as_f64().context("missing consumer timing")?;
        writeln!(out, "| {label} | {ms:.2} |")?;
    }

    writeln!(out, "\n## Runtime and code size\n")?;

    writeln!(
        out,
        "| Optimization | Primitive add (ns) | Typed add (ns) | Native text (bytes) | Wasm code (bytes) |"
    )?;

    writeln!(out, "| --- | ---: | ---: | ---: | ---: |")?;
    let runtime = rows(dir, "runtime.jsonl")?;
    let wasm = rows(dir, "wasm.jsonl")?;

    for level in LEVELS {
        let mut group = runtime.iter().filter(|r| r["level"] == level);
        let raw = sample_median(group.clone(), "/ns_per_operation/primitive_add", samples)?;
        let typed = sample_median(group.clone(), "/ns_per_operation/add", samples)?;

        let text = group
            .next()
            .and_then(|r| r["text_bytes"].as_u64())
            .context("missing native text size")?;

        let code = wasm
            .iter()
            .find(|r| r["level"] == level)
            .and_then(|r| r["code_bytes"].as_u64())
            .context("missing Wasm code size")?;

        writeln!(
            out,
            "| `{level}` | {raw:.2} | {typed:.2} | {text} | {code} |"
        )?;
    }

    writeln!(
        out,
        "\nSizes include the benchmark programs. See `runtime.jsonl` for the other operations and `environment.txt` for the CPU and tool versions."
    )?;

    Ok(())
}

#[test]
fn medians_require_complete_samples() {
    use serde_json::json;
    let rows = [json!({"time": 2}), json!({"time": 7}), json!({"time": 1})];
    assert_eq!(sample_median(rows.iter(), "/time", 3).unwrap(), 2.0);
    assert!(sample_median(rows.iter(), "/time", 4).is_err());
    assert!(sample_median(rows.iter(), "/other", 3).is_err());
}
