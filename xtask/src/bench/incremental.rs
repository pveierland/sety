use super::{Comparison, median, millis, order};
use crate::compiler::{self, Run};
use anyhow::{Result, ensure};
use regex_lite::Regex;
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, process::Command, time::Instant};

/// All three experiments use an uncached compile, cache seed, body-only edit
/// and declaration edit. The normalization report also times a failing edit.
pub(super) fn time_edits(
    lib: &compiler::Library,
    sources: [String; 3],
    invalid: Option<String>,
    row: &mut Value,
) -> Result<()> {
    let tmp = super::workspace()?;
    let name = if invalid.is_some() { "shape" } else { "client" };
    let file = tmp.path().join(format!("{name}.rs"));
    let output = file.with_extension("rmeta");
    let mut cmd = compiler::rustc(lib);
    cmd.arg(&file).args(["--emit=metadata", "-o"]).arg(&output);

    if invalid.is_some() {
        cmd.current_dir(tmp.path());
    } else {
        cmd.arg("--error-format=short");
    }

    for (stage, index) in [("clean", 0), ("warm", 0), ("body", 1), ("declaration", 2)] {
        if stage == "warm" {
            cmd.arg("-C").arg(format!(
                "incremental={}",
                tmp.path().join("cache").display()
            ));
        }

        fs::write(&file, &sources[index])?;
        let start = Instant::now();
        cmd.run()?;
        let elapsed = start.elapsed();

        if invalid.is_some() {
            row[format!("{stage}_ms")] = json!(elapsed.as_millis());
        } else {
            row[stage] = json!(millis(elapsed));
        }

        if stage == "clean" {
            let key = if invalid.is_some() {
                "metadata_bytes"
            } else {
                "metadata"
            };

            row[key] = json!(fs::metadata(&output)?.len());
        }
    }

    if let Some(code) = invalid {
        fs::write(&file, code)?;
        let start = Instant::now();
        let errors = compiler::rejected(&mut cmd)?;
        row["error_ms"] = json!(start.elapsed().as_millis());

        ensure!(
            errors.contains("E0308"),
            "unexpected normalization diagnostic\n{errors}"
        );

        row["diagnostic_bytes"] = json!(errors.len());
    }

    Ok(())
}

// For pre-v7 benchmarks, adapt the declarations while keeping the workload
// and its checks unchanged.
pub(super) fn legacy(source: &str) -> String {
    let mut code = source.to_owned();

    for (profile, bound) in [("unsigned_int", "UnsignedInt"), ("int", "Int")] {
        let repr = Regex::new(&format!(r"(, )?repr = {profile}(\)\]\npub struct \w+<T)")).unwrap();

        code = repr
            .replace_all(&code, format!("$2: sety::{bound}").as_str())
            .into_owned();
    }

    let keys = Regex::new(r"(unit|frame|delta|amount|per|of) = ([\w<>]+)").unwrap();

    keys.replace_all(&code, "$1($2)")
        .replace("sety::Span<", "sety::SpanOf<")
}

const OWNER: &str = include_str!("../../fixtures/benchmarks/consumer.rs");
const TESTS: &str = include_str!("../../fixtures/benchmarks/consumer_tests.rs");

fn validate(lib: &compiler::Library, owner: &str) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let path = tmp.path().join("check.rs");
    let binary = tmp.path().join("check");

    fs::write(
        &path,
        format!("#![no_std]\nuse sety::unit::Byte;\n{owner}\n{TESTS}"),
    )?;

    compiler::rustc(lib)
        .arg("--test")
        .arg(path)
        .arg("-o")
        .arg(&binary)
        .run()?;

    Command::new(binary).read()?;
    Ok(())
}

pub(super) fn consumer(run: &Comparison, modules: usize) -> Result<()> {
    let libs = run.libraries()?;

    // Keep the line layout of the measured client stable across formatter
    // updates.
    let current = OWNER.replace("\n\n", "\n");

    let previous = legacy(&current);

    let body = |name: &str| {
        if name == "previous" {
            previous.as_str()
        } else {
            current.as_str()
        }
    };

    for (name, lib) in &libs {
        validate(lib, body(name))?;
    }

    let mut rows = BTreeMap::new();

    for sample in 0..run.samples.get() {
        for (name, lib) in order(&libs, sample) {
            let mut clean = String::from("#![no_std]\n");

            for i in 0..modules {
                clean.push_str(&format!(
                    "pub mod rows{i} {{ use sety::unit::Byte;\n\n{}\n}}\n",
                    body(name)
                ));
            }

            let edit = clean.replace("self.checked_add(n)", "self.checked_sub(n)");

            let declaration = edit
                .replace("Fixed(u64)", "Fixed(u32)")
                .replace("Guest(u64)", "Guest(u32)");

            ensure!(
                clean != edit && edit != declaration,
                "consumer edit is a no-op"
            );

            let mut row = json!({"build": name, "modules": modules});
            time_edits(lib, [clean, edit, declaration], None, &mut row)?;
            println!("{row}");
            rows.entry(name).or_insert_with(Vec::new).push(row);
        }
    }

    for (name, samples) in rows {
        let mut medians = json!({"medians": name});

        for field in ["clean", "warm", "body", "declaration", "metadata"] {
            let values: Vec<_> = samples.iter().map(|r| r[field].as_f64().unwrap()).collect();
            let value = median(&values);

            medians[field] = if field == "metadata" && samples.len() % 2 == 1 {
                json!(value as u64)
            } else {
                json!(value)
            };
        }

        println!("{medians}");
    }

    Ok(())
}

fn product(names: &[String], sequential: bool) -> String {
    if names.len() == 1 {
        return names[0].clone();
    }

    let mid = if sequential {
        names.len() - 1
    } else {
        names.len() / 2
    };

    format!(
        "Product<{}, {}>",
        product(&names[..mid], sequential),
        product(&names[mid..], sequential)
    )
}

fn shape(atoms: usize, sequential: bool) -> String {
    let mut names: Vec<_> = (0..atoms)
        .map(|i| format!("IndependentSessionCounter{i}"))
        .collect();

    let mut code = String::from("#![no_std]\nuse sety::{Quantity as Q,unit::*};\n");

    for name in &names {
        code.push_str(&format!("#[sety::unit] pub struct {name};\n"));
    }

    code.push_str(&format!("pub type A = {};\n", product(&names, sequential)));
    names.reverse();
    code.push_str(&format!("pub type B = {};\n", product(&names, sequential)));

    // A bare type alias doesn't force normalization. Require both assignments.
    code.push_str("pub fn swap(a:Q<A,u16>,b:Q<B,u16>)->(Q<B,u16>,Q<A,u16>){(a,b)}\n");

    if atoms <= 32 {
        code.push_str("pub fn cancel(q:Q<Per<A,B>,u16>)->Q<One,u16>{q}\n");
    }

    code
}

pub(super) fn normalization(samples: usize) -> Result<()> {
    let lib = compiler::build("", &[])?;

    for sample in 0..samples {
        for atoms in [2, 8, 16, 32, 48, 64] {
            for &sequential in order(&[false, true], sample) {
                let clean = shape(atoms, sequential);
                let edit = clean.replace("{(a,b)}", "{let x = a; (x,b)}");
                let declaration = edit.replace("Counter0", "CounterChanged");
                let invalid = format!("{declaration}pub fn bad(x: Q<A,u8>)->Q<One,u8>{{x}}\n");
                let mut row = json!({"sample": sample, "atoms": atoms, "sequential": sequential});
                time_edits(&lib, [clean, edit, declaration], Some(invalid), &mut row)?;
                println!("{row}");
            }
        }
    }

    Ok(())
}

#[test]
fn previous_owner_uses_legacy_syntax() {
    // Keep the line layout of the measured client stable across formatter
    // updates.
    let current = OWNER.replace("\n\n", "\n");

    let previous = legacy(&current);
    assert!(!previous.contains("repr ="));
    assert!(previous.contains("position(frame(Origin), delta(Size<T>))"));
    assert!(previous.contains("Region<T: sety::UnsignedInt = usize>(sety::SpanOf<Address<T>>)"));
    assert!(previous.contains("Cursor<T: sety::Int>"));
}
