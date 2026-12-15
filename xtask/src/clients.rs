//! A fixture starts with a valid downstream crate. Each "// reject:" block
//! is compiled separately with that same prelude. A pipe separates required
//! diagnostic fragments. Never compile the deliberately invalid cases together.
use crate::compiler::{self, FEATURES, Run};
use anyhow::{Context, Result, ensure};
use std::{fs, path::Path};

fn fixture(
    tmp: &Path,
    library: &compiler::Library,
    name: &str,
    dependencies: &[&str],
) -> Result<usize> {
    let source = fs::read_to_string(format!("xtask/fixtures/clients/{name}.rs"))?;
    let mut parts = source.split("\n// reject: ");

    let control = format!(
        "#![allow(dead_code, unused_imports)]\n{}",
        parts.next().unwrap()
    );

    let file = tmp.join(format!("{name}.rs"));

    let compile = || {
        let mut cmd = compiler::standalone("rustc");

        cmd.args([
            "--edition=2024",
            "--crate-type=lib",
            "--color=never",
            "--out-dir",
        ])
        .arg(tmp);

        let renamed = matches!(name, "producer" | "facade" | "consumer");
        compiler::link(&mut cmd, if renamed { "units" } else { "sety" }, library);

        for dep in dependencies {
            cmd.arg("--extern").arg(format!(
                "{dep}={}",
                tmp.join(format!("lib{dep}.rlib")).display()
            ));
        }

        cmd.arg("-L").arg(tmp).arg(&file);
        cmd
    };

    fs::write(&file, &control)?;
    compile().run()?;
    let mut count = 1;

    for case in parts {
        let (messages, code) = case.split_once('\n').context("missing rejection case")?;

        ensure!(
            !code.trim().is_empty() && !messages.trim().is_empty(),
            "empty case in {name}"
        );

        fs::write(&file, format!("{control}\n{code}"))?;
        let err = compiler::rejected(&mut compile()).with_context(|| format!("{name}\n{code}"))?;

        for expected in messages.split(" | ") {
            ensure!(
                err.contains(expected),
                "{name} expected {expected:?}\n{code}\n{err}"
            );
        }

        count += 1;
    }

    Ok(count)
}

pub fn check() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let tmp = dir.path();
    let mut count = fixture(tmp, &compiler::build("", &[])?, "minimal", &[])?;
    let library = compiler::build(FEATURES, &[])?;

    for name in [
        "input", "hygiene", "must_use", "units", "families", "strings", "producer",
    ] {
        count += fixture(tmp, &library, name, &[])?;
    }

    count += fixture(tmp, &library, "facade", &["producer"])?;
    count += fixture(tmp, &library, "consumer", &["producer", "facade"])?;
    println!("Compiled {count} client cases");
    Ok(())
}

/// Use the storage client's own workspace so its adapters stay out of sety.
pub fn storage() -> Result<()> {
    let manifest = [
        "--locked",
        "--manifest-path",
        "xtask/fixtures/storage-client/Cargo.toml",
    ];

    compiler::cargo().arg("run").args(manifest).run()?;

    compiler::cargo()
        .arg("run")
        .args(manifest)
        .args(["--release", "--example", "allocations"])
        .run()?;

    compiler::cargo()
        .arg("clippy")
        .args(manifest)
        .args(["--all-targets", "--", "-D", "warnings"])
        .run()
}
