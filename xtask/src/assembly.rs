//! Compare reachable assembly with the matching primitive controls. This parser
//! targets the pinned rustc's ELF x86-64 output, including LLVM symbol aliases.
use crate::compiler::{self, FEATURES, LEVELS, Run};
use anyhow::{Context, Result, ensure};
use regex_lite::Regex;
use std::{
    collections::{HashMap, HashSet},
    fs,
};

const PAIRS: &[(&str, &[&str])] = &[
    (
        "typed",
        &[
            "view", "length", "recover", "cast", "check", "compose", "product", "cancel",
        ],
    ),
    (
        "atomic",
        &[
            "load",
            "store",
            "cas",
            "update",
            "try_update",
            "checked",
            "saturating",
            "wrapping",
            "discard_wrap",
            "discard_sat",
        ],
    ),
    ("indexed", &["get", "iter", "indices", "enumerated"]),
];

#[derive(Default, Debug, PartialEq)]
struct Cost {
    instructions: usize,
    calls: usize,
    indirect: usize,
}

#[derive(Default)]
struct Assembly<'a> {
    bodies: HashMap<&'a str, &'a str>,
    aliases: HashMap<&'a str, &'a str>,
}

impl<'a> Assembly<'a> {
    fn parse(source: &'a str) -> Self {
        let mut result = Self::default();

        // A label by itself can also be a constant pool or an exception table.
        let mut offset = 0;

        for line in source.split_inclusive('\n') {
            offset += line.len();
            let line = line.trim();

            if let Some((alias, target)) = line.split_once(" = ") {
                result.aliases.insert(alias, target);
            }

            if let Some(name) = line
                .strip_prefix(".type")
                .and_then(|s| s.trim().strip_suffix(",@function"))
                && let Some(body) = source[offset..]
                    .strip_prefix(name)
                    .and_then(|s| s.strip_prefix(":\n"))
                && let Some((body, _)) = body.split_once("\n.Lfunc_end")
            {
                result.bodies.insert(name, body);
            }
        }

        result
    }

    fn measure(&self, root: &str) -> Result<Cost> {
        let mut pending = vec![root];
        let mut seen = HashSet::new();
        let mut cost = Cost::default();

        while let Some(name) = pending.pop() {
            if !seen.insert(name) {
                continue;
            }

            if let Some(&target) = self.aliases.get(name) {
                pending.push(target);
                continue;
            }

            let body = self
                .bodies
                .get(name)
                .with_context(|| format!("missing assembly for {name}"))?;

            for line in body.lines() {
                if !line.starts_with(char::is_whitespace) {
                    continue;
                }

                let mut words = line.split_whitespace();
                let Some(op) = words.next() else { continue };

                if !op.as_bytes()[0].is_ascii_lowercase() {
                    continue;
                }

                cost.instructions += 1;

                if !matches!(op, "call" | "callq" | "jmp" | "jmpq") {
                    continue;
                }

                let target = words.next().context("branch without target")?;

                if target.starts_with(".L") {
                    continue;
                }

                cost.calls += 1;

                if target.starts_with('*') {
                    cost.indirect += 1;
                } else if self.bodies.contains_key(target) || self.aliases.contains_key(target) {
                    pending.push(target);
                }
            }
        }

        ensure!(cost.instructions > 0, "no instructions for {root}");

        println!(
            "{root:20} {:5} instructions {:3} calls",
            cost.instructions, cost.calls
        );

        Ok(cost)
    }
}

fn verify(source: &str, level: &str) -> Result<()> {
    println!("opt-level={level}");
    let asm = Assembly::parse(source);
    let wide = Regex::new(r"scaled_wide|div_limb|div_large|__(?:udiv|umod|udivmod)ti[34]")?;

    ensure!(
        !wide.is_match(source),
        "native-width arithmetic pulled in a wide divider"
    );

    let optimized = level != "0";

    let measure = |name: &str| -> Result<Cost> {
        let cost = asm.measure(name)?;
        ensure!(cost.indirect == 0, "indirect dispatch in {name}");

        // At -Os the primitive slice also retains Range::next and bounds
        // checks.
        let range = level == "s" && matches!(name, "indices_control" | "indices_indexed");

        ensure!(
            !optimized || cost.calls == 0 || range,
            "unexpected calls in {name}"
        );

        Ok(cost)
    };

    let add = measure("add_control")?;
    let core = measure("add_core")?;
    let nominal = measure("add_nominal")?;
    let mixed = measure("mixed_control")?;
    let typed = measure("mixed_core")?;
    let factor = if optimized { 1 } else { 3 };

    ensure!(
        core.instructions <= factor * add.instructions,
        "addition exceeds budget"
    );

    ensure!(
        typed.instructions <= factor * mixed.instructions,
        "mixed addition exceeds budget"
    );

    ensure!(
        nominal.calls <= core.calls + 1,
        "more than one extra forwarding call"
    );

    if !optimized {
        return Ok(());
    }

    ensure!(
        nominal.instructions <= add.instructions,
        "nominal addition exceeds control"
    );

    for &(suffix, operations) in PAIRS {
        for op in operations {
            let control = measure(&format!("{op}_control"))?;
            let actual = measure(&format!("{op}_{suffix}"))?;

            // rustc 1.96 adds a register move and a separate empty-input
            // return.
            let extra = if level == "s" && *op == "enumerated" {
                3
            } else {
                0
            };

            ensure!(
                actual.calls <= control.calls
                    && actual.instructions <= control.instructions + extra,
                "{op}_{suffix} exceeds control at -O{level}: {actual:?} vs {control:?}"
            );
        }
    }

    measure("split")?;
    let widen = measure("widen")?;
    measure("widen_generic")?;

    ensure!(
        measure("widen_macro")?.instructions <= widen.instructions,
        "const_convert! exceeds inherent conversion"
    );

    for name in [
        "millis",
        "approx",
        "multiple",
        "round_down",
        "midpoint",
        "reverse_sum",
        "width",
        "narrow",
    ] {
        measure(name)?;
    }

    Ok(())
}

pub fn check() -> Result<()> {
    let library = compiler::build(FEATURES, &[])?;
    let tmp = tempfile::tempdir()?;
    let output = tmp.path().join("codegen.s");

    let emit = |source: &str, args: &[&str]| -> Result<String> {
        compiler::rustc(&library)
            .args([
                "--emit=asm",
                "-Ccodegen-units=1",
                "-Crelocation-model=static",
                source,
            ])
            .args(args)
            .arg("-o")
            .arg(&output)
            .run()?;

        Ok(fs::read_to_string(&output)?)
    };

    // Reject dead arithmetic instantiations even outside the reachable graph.
    let add = emit("xtask/fixtures/assembly/codegen.rs", &["--cfg", "add_only"])?;

    let symbol = Regex::new(r"(?m)^_ZN4core3num\d+_\$LT\$impl\$u20\$(\w+)\$GT\$11checked_add17h")?;

    let types: Vec<_> = symbol
        .captures_iter(&add)
        .map(|cap| cap[1].to_owned())
        .collect();

    ensure!(
        types == ["u64"],
        "unexpected checked_add instantiations {types:?}"
    );

    for level in LEVELS {
        let opt = format!("-Copt-level={level}");
        verify(&emit("xtask/fixtures/assembly/codegen.rs", &[&opt])?, level)?;

        // At -Os even the u128 primitive can use the compiler division helper.
        let source = emit("xtask/fixtures/assembly/fraction.rs", &[&opt])?;

        ensure!(
            !source.contains("div_limb") && !source.contains("div_large"),
            "fraction reached multi-limb division"
        );

        let asm = Assembly::parse(&source);
        let control = asm.measure("fraction_control")?;
        let typed = asm.measure("fraction_typed")?;

        if level == "0" {
            ensure!(
                typed.instructions <= 2 * control.instructions,
                "shrinking ratio retained the general scaling engine"
            );
        } else {
            ensure!(typed == control, "fraction differs from primitive control");
        }
    }

    Ok(())
}

#[test]
fn follows_aliases_and_counts_each_body_once() {
    let assembly = Assembly::parse(
        ".type a,@function\na:\n callq b\n jmp c\n.Lfunc_end0:\nb = c\n.type c,@function\nc:\n jmp .Llocal\n callq *%rax\n retq\n.Lfunc_end1:\n",
    );

    assert_eq!(
        assembly.measure("a").unwrap(),
        Cost {
            instructions: 5,
            calls: 3,
            indirect: 1
        }
    );

    assert!(assembly.measure("absent").is_err());
}
