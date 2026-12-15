use crate::compiler::{self, LEVELS, Run};
use anyhow::{Context, Result, ensure};
use serde_json::json;
use std::{collections::BTreeMap, path::Path, process::Command};

fn compile(level: &str, binary: &Path) -> Result<usize> {
    let flags: &[&str] = if level == "0" { &[] } else { &["--release"] };
    let lib = compiler::build("", flags)?;
    let mut rustc = compiler::standalone("rustc");
    compiler::link(&mut rustc, "sety", &lib);

    rustc
        .args(["--edition=2024", "-Ccodegen-units=1"])
        .arg(format!("-Copt-level={level}"))
        .arg("-o")
        .arg(binary)
        .arg("xtask/fixtures/benchmarks/kernels.rs")
        .run()?;

    let sizes = Command::new("size").arg("-A").arg(binary).read()?;

    let text = sizes
        .lines()
        .find_map(|line| {
            let mut fields = line.split_whitespace();

            if fields.next()? == ".text" {
                fields.next()
            } else {
                None
            }
        })
        .context("missing .text in size -A output")?;

    Ok(text.parse()?)
}

fn run(binary: &Path, count: usize) -> Result<BTreeMap<String, f64>> {
    let output = Command::new(binary).arg(count.to_string()).read()?;
    let mut timings = BTreeMap::new();
    let mut sums = BTreeMap::new();

    for line in output.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();

        let [name, n, time, sum] = fields.as_slice() else {
            anyhow::bail!("invalid runtime data {line}")
        };

        let n = n.parse::<u64>()?;

        ensure!(
            n != 0 && sums.insert(*name, *sum).is_none(),
            "invalid runtime data {line}"
        );

        let ns = time.parse::<u64>()? as f64 / n as f64;
        timings.insert((*name).to_owned(), (ns * 10_000.0).round() / 10_000.0);
    }

    for label in [
        "add",
        "mixed",
        "widen",
        "millis",
        "iter",
        "two_thirds",
        "composition",
    ] {
        let raw = match label {
            "two_thirds" | "composition" => "primitive".to_owned(),
            _ => format!("primitive_{label}"),
        };

        ensure!(
            sums.contains_key(label) && sums.get(label) == sums.get(raw.as_str()),
            "checksum mismatch for {label}"
        );
    }

    Ok(timings)
}

pub(super) fn measure(samples: usize, iterations: usize) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let binary = tmp.path().join("kernels");

    for level in LEVELS {
        let text = compile(level, &binary)?;

        let count = if level == "0" {
            iterations.min(20_000)
        } else {
            iterations
        };

        run(&binary, count)?;

        for sample in 0..samples {
            let timings = run(&binary, count)?;

            println!(
                "{}",
                json!({
                    "level": level,
                    "count": count,
                    "sample": sample,
                    "text_bytes": text,
                    "ns_per_operation": timings,
                })
            );
        }
    }

    Ok(())
}
