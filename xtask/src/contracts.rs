use crate::compiler::{self, FEATURES, Run, rejected, rustc};
use anyhow::{Result, ensure};

pub fn check() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let minimal = compiler::build("", &[])?;

    let probe = || {
        let mut cmd = rustc(&minimal);

        cmd.arg("--out-dir").arg(tmp.path()).args([
            "--emit=metadata",
            "--error-format=short",
            "xtask/fixtures/contracts/const_convert.rs",
        ]);

        cmd
    };

    probe().run()?;

    for (case, message, count) in [
        ("wrong_source", "error[E0308]", 2),
        ("wrong_input", "error[E0308]", 2),
        ("wrong_output", "error[E0308]", 2),
        ("wrong_mode", "error[E0308]", 1),
        ("legacy", "expected const_convert!", 1),
        ("missing", "expected const_convert!", 1),
        ("unknown", "expected const_convert!", 1),
        (
            "private_width_table",
            "cannot find `width_pairs` in `sety`",
            1,
        ),
    ] {
        let stderr = rejected(probe().args(["--cfg", case]))?;
        let errors: Vec<_> = stderr.lines().filter(|s| s.contains(": error")).collect();

        ensure!(
            errors.len() == count && errors.iter().all(|s| s.contains(message)),
            "unexpected diagnostics for {case}\n{stderr}"
        );
    }

    let lib = compiler::build(FEATURES, &[])?;
    let mut readme = compiler::standalone("rustdoc");
    compiler::link(&mut readme, "sety", &lib);

    readme
        .args(["--edition=2024", "--test", "README.md"])
        .run()?;

    rustc(&lib)
        .arg("--out-dir")
        .arg(tmp.path())
        .args(["--emit=metadata", "xtask/fixtures/contracts/signatures.rs"])
        .run()?;

    // Force monomorphization so deferred scale checks run, even at zero.
    let metadata = || {
        let mut cmd = rustc(&lib);

        cmd.arg("--out-dir")
            .arg(tmp.path())
            .args(["--emit=obj", "xtask/fixtures/contracts/metadata.rs"]);

        cmd
    };

    let mut valid = metadata();

    for proof in [
        "point",
        "rounded",
        "interval",
        "amount",
        "per",
        "view",
        "table",
        "atomic_new",
        "atomic_macro",
        "atomic_frame",
    ] {
        valid.args(["--cfg", proof]);
    }

    valid.run()?;

    for proof in ["composite", "reciprocal", "identity"] {
        let stderr = rejected(metadata().args(["--cfg", proof]))?;

        ensure!(
            stderr.contains("error[E0080]") && stderr.contains("scale key must be prime"),
            "invalid metadata for {proof}\n{stderr}"
        );
    }

    Ok(())
}
