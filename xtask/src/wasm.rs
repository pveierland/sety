use crate::compiler::{self, LEVELS, Run};
use anyhow::{Context, Result, bail, ensure};
use serde_json::json;
use std::{fs, process::Command};

const TARGET: &str = "wasm32-unknown-unknown";

// Node validates the module. Read the length of its code section (unsigned
// LEB128).
fn code_size(module: &[u8]) -> Result<usize> {
    let mut bytes = module.get(8..).context("missing Wasm header")?;

    while let Some((&section, rest)) = bytes.split_first() {
        bytes = rest;
        let mut length = 0usize;

        for shift in (0..35).step_by(7) {
            let (&octet, rest) = bytes
                .split_first()
                .context("truncated Wasm section length")?;

            bytes = rest;
            ensure!(shift < 28 || octet < 16, "invalid Wasm section length");
            length |= usize::from(octet & 127) << shift;

            if octet < 128 {
                break;
            }
        }

        bytes = bytes.get(length..).context("truncated Wasm section")?;

        if section == 10 {
            return Ok(length);
        }
    }

    bail!("missing Wasm code section")
}

pub fn check() -> Result<()> {
    let libs = compiler::artifacts("build", "", &["--target", TARGET, "--release"])?;
    let lib = libs.get("sety").context("missing Wasm library")?;

    let host = libs
        .get("sety_macros")
        .map(|library| &library.deps)
        .context("missing host macro directory")?;

    let tmp = tempfile::tempdir()?;
    let output = tmp.path().join("client.wasm");

    for level in LEVELS {
        let mut rustc = compiler::standalone("rustc");
        compiler::link(&mut rustc, "sety", lib);

        rustc
            .args([
                "--target",
                TARGET,
                "--edition=2024",
                "--crate-type=cdylib",
                "-Cpanic=abort",
            ])
            .arg(format!("-Copt-level={level}"))
            .arg("-L")
            .arg(format!("dependency={}", host.display()))
            .args(["xtask/fixtures/wasm.rs", "-o"])
            .arg(&output)
            .run()?;

        Command::new("node")
            .arg("-e")
            .arg(
                r#"
            const bytes = require("fs").readFileSync(process.argv[1]);
            const {check} = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
            if (check() !== 32) throw new Error("wrong pointer width");
        "#,
            )
            .arg(&output)
            .run()?;

        let module = fs::read(&output)?;

        println!(
            "{}",
            json!({
                "level": level,
                "width_cases": 360,
                "high_offset": 1u64 << 32,
                "module_bytes": module.len(),
                "code_bytes": code_size(&module)?,
            })
        );
    }

    Ok(())
}

#[test]
fn counts_only_code_bytes() {
    let mut bytes = vec![0; 8];
    bytes.extend([1, 1, 0, 10, 128, 1]);
    assert!(code_size(&bytes).is_err());
    bytes.extend([0; 128]);
    assert_eq!(code_size(&bytes).unwrap(), 128);
}
