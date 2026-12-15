//! Verify the rendered book and run each group of examples with only the
//! dependencies demonstrated by that section.
use crate::compiler::{self, Run};
use anyhow::{Context, Result, ensure};
use html5ever::{parse_document, tendril::TendrilSink};
use markup5ever_rcdom::{Handle, NodeData, RcDom};
use percent_encoding::percent_decode_str;
use regex_lite::Regex;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    process::Command,
};

#[derive(Default)]
struct Page {
    anchors: BTreeSet<String>,
    links: Vec<String>,
}

impl Page {
    fn parse(html: &str) -> Self {
        let dom = parse_document(RcDom::default(), Default::default()).one(html);
        let mut page = Self::default();
        page.visit(&dom.document);
        page
    }

    fn visit(&mut self, node: &Handle) {
        if let NodeData::Element { name, attrs, .. } = &node.data {
            for attribute in attrs.borrow().iter() {
                match attribute.name.local.as_ref() {
                    "id" => {
                        self.anchors.insert(attribute.value.to_string());
                    }
                    "href" if name.local.as_ref() == "a" => {
                        self.links.push(attribute.value.to_string())
                    }
                    _ => {}
                }
            }
        }

        for child in node.children.borrow().iter() {
            self.visit(child);
        }
    }
}

fn verify_links(out: &Path, pages: &BTreeMap<String, Page>) -> Result<()> {
    for (name, page) in pages {
        for href in &page.links {
            let (before, anchor) = href.split_once('#').unwrap_or((href, ""));
            let path = before.split('?').next().unwrap();

            if path.starts_with("//") || path.contains(':') {
                continue;
            }

            let path = percent_decode_str(path).decode_utf8()?;

            let target = if path.is_empty() {
                name
            } else {
                path.trim_start_matches("./")
            };

            ensure!(out.join(target).is_file(), "{name} has broken link {href}");

            if !anchor.is_empty() {
                let id = percent_decode_str(anchor).decode_utf8()?;

                ensure!(
                    pages
                        .get(target)
                        .is_some_and(|p| p.anchors.contains(id.as_ref())),
                    "{name} links to missing anchor {href}"
                );
            }
        }
    }

    Ok(())
}

fn chapters() -> Result<BTreeSet<String>> {
    let mut chapters = BTreeSet::new();

    for entry in fs::read_dir("book")? {
        let path = entry?.path();

        if path.extension().is_some_and(|ext| ext == "md") && !path.ends_with("SUMMARY.md") {
            chapters.insert(
                path.file_name()
                    .unwrap()
                    .to_str()
                    .context("invalid chapter name")?
                    .to_owned(),
            );
        }
    }

    let summary = fs::read_to_string("book/SUMMARY.md")?;
    let mut linked = BTreeSet::new();

    for link in Regex::new(r"\]\(([^)]+\.md)\)")?.captures_iter(&summary) {
        ensure!(
            linked.insert(link[1].to_owned()),
            "duplicate chapter {}",
            &link[1]
        );
    }

    ensure!(
        chapters == linked && !chapters.is_empty(),
        "unlisted or missing chapters {:?}",
        chapters.symmetric_difference(&linked).collect::<Vec<_>>()
    );

    Ok(chapters)
}

fn navigation(out: &Path, chapters: &BTreeSet<String>) -> Result<()> {
    Command::new("mdbook")
        .args(["build", "--dest-dir"])
        .arg(out)
        .run()?;

    let mut pages = BTreeMap::new();

    for name in chapters {
        let file = format!("{}.html", name.trim_end_matches(".md"));

        let html =
            fs::read_to_string(out.join(&file)).with_context(|| format!("reading {file}"))?;

        pages.insert(file, Page::parse(&html));
    }

    verify_links(out, &pages)?;
    println!("Verified navigation and links for {} chapters", pages.len());
    Ok(())
}

#[derive(Default)]
struct Group {
    names: Vec<String>,
    source: String,
}

fn collect(groups: &mut BTreeMap<String, Group>, name: &str, source: &str) -> Result<()> {
    let mut features = "";
    let mut section = String::new();

    // An unmarked chapter always begins with the default library.
    for line in source.lines().map(Some).chain([None]) {
        if let Some(text) = line
            && !text.starts_with("<!-- test-features")
        {
            section.push_str(text);
            section.push('\n');
            continue;
        }

        if section.contains("```rust") || section.contains("```compile_fail") {
            let group = groups.entry(features.to_owned()).or_default();
            group.names.push(name.to_owned());
            group.source.push_str(&section);
            group.source.push('\n');
        }

        section.clear();

        if let Some(text) = line {
            features = text
                .strip_prefix("<!-- test-features: ")
                .and_then(|s| s.strip_suffix(" -->"))
                .with_context(|| format!("invalid feature directive in {name}: {text}"))?;
        }
    }

    Ok(())
}

fn examples(out: &Path, chapters: &BTreeSet<String>) -> Result<()> {
    let mut groups = BTreeMap::new();

    for name in chapters {
        collect(
            &mut groups,
            name,
            &fs::read_to_string(Path::new("book").join(name))?,
        )?;
    }

    ensure!(!groups.is_empty(), "missing book examples");

    for (features, group) in groups {
        let mut rustdoc = compiler::standalone("rustdoc");
        rustdoc.args(["--edition=2024", "--test"]);
        let mut deps = vec!["sety"];

        if features.split(',').any(|s| s == "serde") {
            deps.extend(["serde", "serde_json"]);
        }

        if features.split(',').any(|s| s == "zerocopy-0_8") {
            deps.push("zerocopy");
        }

        let libs = if deps.len() == 1 {
            compiler::artifacts("build", &features, &[])?
        } else {
            // Ask Cargo for the dev dependencies of a single integration test.
            compiler::artifacts("test", &features, &["--no-run", "--test", "storage_serde"])?
        };

        for name in deps {
            compiler::link(
                &mut rustdoc,
                name,
                libs.get(name).with_context(|| format!("missing {name}"))?,
            );
        }

        let label = if features.is_empty() {
            "core"
        } else {
            &features
        };

        println!("Testing {label}: {}", group.names.join(", "));
        let path = out.join(format!("examples-{label}.md"));
        fs::write(&path, group.source)?;
        rustdoc.arg(path).run()?;
    }

    Ok(())
}

pub fn check() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let chapters = chapters()?;
    navigation(Path::new("target/book"), &chapters)?;
    examples(tmp.path(), &chapters)
}

#[test]
fn feature_directives_are_local_to_each_chapter() {
    let mut groups = BTreeMap::new();

    collect(
        &mut groups,
        "one",
        "```rust\n```\n<!-- test-features: alloc -->\n```compile_fail\n```",
    )
    .unwrap();

    collect(&mut groups, "two", "```rust\n```").unwrap();
    assert_eq!(groups[""].names, ["one", "two"]);
    assert_eq!(groups["alloc"].names, ["one"]);
}

#[test]
fn detects_missing_pages_and_anchors() {
    let tmp = tempfile::tempdir().unwrap();
    fs::write(tmp.path().join("a.html"), "").unwrap();

    let validate = |href: &str| {
        let html = format!(r#"<h1 id="x-y"></h1><a href="{href}">link</a>"#);

        verify_links(
            tmp.path(),
            &BTreeMap::from([("a.html".to_string(), Page::parse(&html))]),
        )
    };

    assert!(validate("#x%2Dy").is_ok());
    assert!(validate("a.html#missing").is_err());
    assert!(validate("missing.html").is_err());
}
