//! Check the public crates as Cargo sees them after workspace inheritance.
use crate::compiler::{self, Run};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

pub fn check() -> Result<()> {
    let metadata = compiler::metadata()?;

    let packages = metadata["packages"]
        .as_array()
        .context("missing packages")?;

    check_metadata(packages)?;

    for name in ["sety", "sety-macros"] {
        let files = compiler::cargo()
            .args(["package", "--locked", "--list", "-p", name])
            .read()?;

        check_files(&files).with_context(|| format!("checking {name} package contents"))?;
        println!("{name} includes {} files", files.lines().count());
    }

    Ok(())
}

fn check_metadata(packages: &[Value]) -> Result<()> {
    let find = |name: &str| {
        packages
            .iter()
            .find(|p| p["name"] == name)
            .with_context(|| format!("missing {name} package"))
    };

    let library = find("sety")?;
    let macros = find("sety-macros")?;

    let version = library["version"]
        .as_str()
        .context("missing sety version")?;

    ensure!(
        packages.len() == 2,
        "unexpected member of the release workspace"
    );

    ensure!(
        macros["version"] == version,
        "expected sety-macros {version}"
    );

    let pin = format!("={version}");

    let dependencies = library["dependencies"]
        .as_array()
        .context("missing sety dependencies")?;

    ensure!(
        dependencies
            .iter()
            .any(|d| d["name"] == "sety-macros" && d["kind"].is_null() && d["req"] == pin),
        "sety must depend on sety-macros {pin}"
    );

    for package in packages {
        let name = &package["name"];

        ensure!(
            package["publish"] == json!(["crates-io"]),
            "check the publish registry for {name}"
        );

        ensure!(
            package["license"] == "MIT OR Apache-2.0",
            "check the license for {name}"
        );
    }

    ensure!(
        library["metadata"]["docs"]["rs"]["all-features"] == true,
        "docs.rs must document every sety feature"
    );

    Ok(())
}

fn check_files(files: &str) -> Result<()> {
    let required = [
        "Cargo.toml",
        "README.md",
        "LICENSE-APACHE",
        "LICENSE-MIT",
        "src/lib.rs",
    ];

    for name in required {
        ensure!(files.lines().any(|file| file == name), "missing {name}");
    }

    for file in files.lines() {
        let generated = matches!(
            file,
            ".cargo_vcs_info.json" | "Cargo.lock" | "Cargo.toml.orig"
        );

        let source =
            (file.starts_with("src/") || file.starts_with("tests/")) && file.ends_with(".rs");

        ensure!(
            generated || source || required.contains(&file),
            "unexpected file {file}"
        );
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn package_requires_documentation_and_excludes_local_files() {
        let files =
            "Cargo.toml\nREADME.md\nLICENSE-APACHE\nLICENSE-MIT\nsrc/lib.rs\ntests/read.rs\n";

        check_files(files).unwrap();

        for missing in ["README.md", "LICENSE-APACHE", "LICENSE-MIT"] {
            assert!(check_files(&files.replace(missing, "")).is_err());
        }

        for extra in [
            "src/output.txt",
            "tests/report.jsonl",
            "target/release",
            "notes.rs",
        ] {
            assert!(check_files(&format!("{files}{extra}")).is_err());
        }
    }

    #[test]
    fn release_requires_matching_versions_and_an_exact_dependency() {
        let mut packages = [
            json!({
                "name": "sety", "version": "0.1.0", "publish": ["crates-io"],
                "license": "MIT OR Apache-2.0", "metadata": {"docs":{"rs":{"all-features":true}}},
                "dependencies": [{"name":"sety-macros", "kind":null, "req":"=0.1.0"}]
            }),
            json!({
                "name":"sety-macros", "version":"0.1.0", "publish": ["crates-io"],
                "license": "MIT OR Apache-2.0"
            }),
        ];

        check_metadata(&packages).unwrap();
        packages[1]["version"] = json!("0.1.1");
        assert!(check_metadata(&packages).is_err());
        packages[1]["version"] = json!("0.1.0");
        packages[0]["dependencies"][0]["req"] = json!("^0.1.0");
        assert!(check_metadata(&packages).is_err());
    }
}
