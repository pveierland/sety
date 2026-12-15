use super::{Comparison, median, millis, order};
use crate::compiler::{self, FEATURES, Run};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::{
    fs,
    io::{BufRead, BufReader},
    path::Path,
    process::{Command, Stdio},
    time::Instant,
};

#[cfg(unix)]
fn cpu_seconds() -> Result<f64> {
    use nix::sys::{
        resource::{UsageWho, getrusage},
        time::TimeValLike,
    };

    let usage = getrusage(UsageWho::RUSAGE_CHILDREN)?;
    Ok((usage.user_time() + usage.system_time()).num_microseconds() as f64 / 1e6)
}

#[cfg(not(unix))]
fn cpu_seconds() -> Result<f64> {
    anyhow::bail!("this measurement requires Unix child CPU usage")
}

fn sample_cold(path: &Path, build: &str, sample: usize, jobs: usize) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let mut cargo = compiler::cargo();

    cargo
        .current_dir(path)
        .env("CARGO_TARGET_DIR", tmp.path())
        .env("CARGO_BUILD_BUILD_DIR", tmp.path())
        .env("CARGO_INCREMENTAL", "0")
        .args([
            "check",
            "--locked",
            "--quiet",
            "-p",
            "sety",
            "--no-default-features",
            "--jobs",
            &jobs.to_string(),
            "--message-format=json-render-diagnostics",
        ])
        .stdout(Stdio::piped());

    let mut events = json!({});
    let cpu = cpu_seconds()?;
    let start = Instant::now();
    let mut child = cargo.spawn()?;
    let stdout = child.stdout.take().unwrap();

    for line in BufReader::new(stdout).lines() {
        let msg: Value = serde_json::from_str(&line?)?;

        if msg["reason"] == "compiler-artifact"
            && let Some(name) = msg["target"]["name"].as_str()
            && (matches!(name, "sety" | "typenum")
                || (name.starts_with("sety_") && msg["target"]["kind"][0] == "proc-macro"))
        {
            events[name] = json!(millis(start.elapsed()));
        }
    }

    ensure!(
        child.wait()?.success() && events.get("sety").is_some(),
        "cold build failed in {}",
        path.display()
    );

    let wall_ms = millis(start.elapsed());
    let cpu_ms = ((cpu_seconds()? - cpu) * 100_000.0).round() / 100.0;

    println!(
        "{}",
        json!({
            "sample": sample,
            "build": build,
            "jobs": jobs,
            "wall_ms": wall_ms,
            "cpu_ms": cpu_ms,
            "declaration_macros": events.get("sety_macros").is_some(),
            "completed_ms": events,
        })
    );

    Ok(())
}

pub(super) fn cold(baseline: Option<&Path>, samples: usize, jobs: usize) -> Result<()> {
    let mut roots = vec![("current", std::env::current_dir()?)];

    if let Some(path) = baseline {
        roots.push(("previous", path.canonicalize()?));
    }

    for sample in 0..samples {
        for (name, path) in order(&roots, sample) {
            sample_cold(path, name, sample, jobs)?;
        }
    }

    Ok(())
}

const PROFILES: [(&str, &str); 13] = [
    ("fixed", ""),
    ("unsigned", "unsigned_int"),
    ("signed", "signed_int"),
    ("int", "int"),
    ("float", "float"),
    ("wire", "[u32, u64]"),
    ("one", "[u32]"),
    ("three", "[u32, u64, usize]"),
    ("four", "[u32, i32, u64, i64]"),
    ("casts", "int, conversion_traits = none"),
    ("add", "int, ops = add"),
    ("affine", "int, ops = affine"),
    ("all", "int, ops = all"),
];

pub(super) fn families(run: &Comparison, count: usize) -> Result<()> {
    let mut libraries = run.libraries()?;

    // This comparison accepts a second library with the same declaration
    // syntax.
    libraries.reverse();

    let samples = run.samples.get();

    println!(
        "{}{} declarations, {samples} clean checks, features {FEATURES}",
        Command::new("rustc").arg("--version").read()?,
        count
    );

    let dir = super::workspace()?;
    let path = dir.path().join("consumer.rs");

    for (profile, repr) in PROFILES {
        let (options, field) = if repr.is_empty() {
            (String::new(), "(u64)")
        } else {
            (format!(", repr = {repr}"), "<T>(T)")
        };

        let mut source = String::from("#![no_std]\n");

        for i in 0..count {
            source.push_str(&format!(
                "#[sety::quantity(unit = sety::unit::Byte{options})]\npub struct Count{i}{field};\n"
            ));
        }

        fs::write(&path, source)?;
        let mut measurements = std::collections::BTreeMap::new();

        for sample in 0..samples {
            for (name, lib) in order(&libraries, sample) {
                let name = if *name == "previous" {
                    "baseline"
                } else {
                    name
                };

                let output = dir.path().join(format!("{name}.rmeta"));
                let mut cmd = compiler::rustc(lib);
                cmd.args(["--emit=metadata", "-o"]).arg(&output).arg(&path);
                let cpu = cpu_seconds()?;
                let start = Instant::now();
                cmd.run()?;
                let elapsed = start.elapsed().as_secs_f64();
                let used = cpu_seconds()? - cpu;

                let (wall, times) = measurements
                    .entry(name)
                    .or_insert_with(|| (Vec::new(), Vec::new()));

                wall.push(elapsed);
                times.push(used);
            }
        }

        for (name, (wall, cpu)) in measurements {
            let size = fs::metadata(dir.path().join(format!("{name}.rmeta")))
                .context("missing family metadata")?
                .len();

            let raw = wall
                .iter()
                .map(|t| format!("{t:.4}"))
                .collect::<Vec<_>>()
                .join(" ");

            println!(
                "{profile:12} {name:9} {size:9} bytes  median wall {:.4}s  cpu {:.4}s  wall samples {raw}",
                median(&wall),
                median(&cpu)
            );
        }
    }

    Ok(())
}
