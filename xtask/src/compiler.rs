//! Compile downstream crates against the exact artifacts reported by Cargo.
//! Never pick an rlib by globbing a target directory shared by feature sets.
use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    process::Command,
};

pub const FEATURES: &str = "alloc,atomic";
pub const LEVELS: [&str; 3] = ["0", "3", "s"];

pub trait Run {
    fn run(&mut self) -> Result<()>;
    fn read(&mut self) -> Result<String>;
}

impl Run for Command {
    fn run(&mut self) -> Result<()> {
        let status = self
            .status()
            .with_context(|| format!("starting {self:?}"))?;

        ensure!(status.success(), "{self:?} exited with {status}");
        Ok(())
    }

    fn read(&mut self) -> Result<String> {
        let out = self
            .output()
            .with_context(|| format!("starting {self:?}"))?;

        ensure!(
            out.status.success(),
            "{self:?} failed\n{}\n{}",
            String::from_utf8_lossy(&out.stderr),
            String::from_utf8_lossy(&out.stdout)
        );

        Ok(String::from_utf8(out.stdout)?)
    }
}

pub fn cargo() -> Command {
    Command::new(env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}

// Cargo can place final outputs and intermediate dependencies in separate
// directories. The rmeta in the same Cargo event identifies the latter.
pub struct Library {
    file: PathBuf,
    pub deps: PathBuf,
}

impl Library {
    pub fn new(file: PathBuf, metadata: Option<&Path>) -> Self {
        let parent = metadata
            .unwrap_or(&file)
            .parent()
            .expect("artifact directory");

        let deps = if parent.ends_with("deps") {
            parent.to_owned()
        } else {
            parent.join("deps")
        };

        Self { file, deps }
    }
}

pub fn artifacts(
    action: &str,
    features: &str,
    extra: &[&str],
) -> Result<BTreeMap<String, Library>> {
    let output = cargo()
        .args([
            action,
            "--locked",
            "-p",
            "sety",
            "--no-default-features",
            "--features",
            features,
            "--message-format=json-render-diagnostics",
        ])
        .args(extra)
        .read()?;

    let mut libs = BTreeMap::new();

    for line in output.lines() {
        let msg: Value = serde_json::from_str(line)?;

        if msg["reason"] != "compiler-artifact" {
            continue;
        }

        let name = msg["target"]["name"]
            .as_str()
            .context("artifact without name")?;

        let files = msg["filenames"].as_array().context("missing filenames")?;
        let paths = files.iter().filter_map(Value::as_str).map(Path::new);

        let metadata = paths
            .clone()
            .find(|p| p.extension().is_some_and(|e| e == "rmeta"));

        for path in paths {
            if path
                .extension()
                .is_some_and(|e| e == "rlib" || e == env::consts::DLL_EXTENSION)
            {
                libs.insert(name.to_owned(), Library::new(path.to_owned(), metadata));
            }
        }
    }

    Ok(libs)
}

pub fn build(features: &str, extra: &[&str]) -> Result<Library> {
    artifacts("build", features, extra)?
        .remove("sety")
        .context("missing sety rlib")
}

pub fn link(cmd: &mut Command, name: &str, library: &Library) {
    cmd.arg("--extern")
        .arg(format!("{name}={}", library.file.display()))
        .arg("-L")
        .arg(format!("dependency={}", library.deps.display()));
}

// Cargo sets its own package name and version for the xtask process.
// Standalone rustc fixtures must not inherit that identity. Both values
// participate in sety's default unit ordering keys.
pub fn standalone(tool: &str) -> Command {
    let mut command = Command::new(tool);

    for key in [
        "CARGO_PKG_NAME",
        "CARGO_PKG_VERSION",
        "CARGO_MANIFEST_DIR",
        "CARGO_MANIFEST_PATH",
        "CARGO_CRATE_NAME",
        "CARGO_BIN_NAME",
    ] {
        command.env_remove(key);
    }

    command
}

pub fn rustc(library: &Library) -> Command {
    let mut cmd = standalone("rustc");
    cmd.args(["--edition=2024", "--crate-type=lib"]);
    link(&mut cmd, "sety", library);
    cmd
}

// A compiler crash must never satisfy an expected rejection.
pub fn rejected(cmd: &mut Command) -> Result<String> {
    let out = cmd.output().with_context(|| format!("running {cmd:?}"))?;
    let err = String::from_utf8(out.stderr)?;

    ensure!(
        out.status.code().is_some_and(|c| c != 0 && c != 101)
            && !err.contains("internal compiler error")
            && !err.contains("proc macro panicked"),
        "expected a compiler diagnostic from {cmd:?}, got {}\n{err}",
        out.status
    );

    Ok(err)
}

pub fn metadata() -> Result<Value> {
    Ok(serde_json::from_str(
        &cargo()
            .args(["metadata", "--locked", "--no-deps", "--format-version=1"])
            .read()?,
    )?)
}

pub fn features() -> Result<()> {
    let metadata = metadata()?;

    let sety = metadata["packages"]
        .as_array()
        .context("missing packages")?
        .iter()
        .find(|p| p["name"] == "sety")
        .context("missing sety package")?;

    let names: Vec<_> = sety["features"]
        .as_object()
        .context("missing features")?
        .keys()
        .map(String::as_str)
        .collect();

    ensure!(
        names == ["alloc", "atomic", "serde", "zerocopy-0_8"],
        "unexpected features {names:?}"
    );

    for mask in 0..1 << names.len() {
        let selected = names
            .iter()
            .enumerate()
            .filter_map(|(i, &name)| (mask & (1 << i) != 0).then_some(name))
            .collect::<Vec<_>>()
            .join(",");

        println!(
            "Checking {}",
            if selected.is_empty() {
                "minimal"
            } else {
                &selected
            }
        );

        cargo()
            .args([
                "check",
                "--quiet",
                "--locked",
                "-p",
                "sety",
                "--no-default-features",
                "--features",
                &selected,
            ])
            .run()?;
    }

    Ok(())
}

pub fn isolated() -> Result<()> {
    let libs = artifacts("build", "", &[])?;

    let macros: Vec<_> = libs
        .iter()
        .filter(|(_, lib)| {
            lib.file
                .extension()
                .is_some_and(|ext| ext == env::consts::DLL_EXTENSION)
        })
        .map(|(name, _)| name.as_str())
        .collect();

    ensure!(
        macros == ["sety_macros"],
        "unexpected host macro crates {macros:?}"
    );

    let arithmetic = libs.get("typenum").context("missing typenum")?;
    let tmp = tempfile::tempdir()?;
    let bin = tmp.path().join("isolated");
    let mut cmd = standalone("rustc");

    cmd.args(["--edition=2024", "-Dwarnings", "--extern"])
        .arg(format!("typenum={}", arithmetic.file.display()))
        .arg("xtask/fixtures/isolated.rs");

    // No -L or --extern sety. Accidental dependencies on adapters must fail.
    let mut test = standalone("rustc");

    test.args(cmd.get_args()).args(["--test", "-o"]).arg(&bin);

    cmd.args(["--crate-type=lib", "--emit=metadata", "--out-dir"])
        .arg(tmp.path())
        .run()?;

    test.run()?;
    Command::new(bin).run()
}

#[test]
fn finds_dependencies_outside_the_target_directory() {
    let lib = Library::new(
        "target/debug/libsety.rlib".into(),
        Some(Path::new("build/debug/deps/libsety-123.rmeta")),
    );

    assert_eq!(lib.deps, Path::new("build/debug/deps"));
    let baseline = Library::new("previous/debug/libsety.rlib".into(), None);
    assert_eq!(baseline.deps, Path::new("previous/debug/deps"));
}
