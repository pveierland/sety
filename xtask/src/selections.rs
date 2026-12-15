//! Generate ordinary downstream crates in batches. Eligibility is determined
//! independently of the expander, by pairing the widths of opposite signs.
use crate::compiler::{self, Run};
use anyhow::{Context, Result, ensure};
use std::{collections::BTreeSet, fmt::Write, fs, thread};

const PRIMITIVES: [&str; 14] = [
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32",
    "f64",
];

type Set = Vec<&'static str>;

fn eligible(members: &Set) -> bool {
    let widths = |prefix: char| {
        members
            .iter()
            .filter_map(|s| s.strip_prefix(prefix))
            .collect::<BTreeSet<_>>()
    };

    let (u, i, f) = (widths('u'), widths('i'), widths('f'));

    if !f.is_empty() {
        return u.is_empty() && i.is_empty();
    }

    u.is_empty() || i.is_empty() || u == i
}

// Compare ranges without constructing u128::MAX + 1. A pointer destination
// must work at 16 bits and a pointer source can outgrow any fixed width.
fn total(src: &str, dst: &str) -> bool {
    if src.starts_with('f') {
        return src == "f32";
    }

    let signed = src.starts_with('i');
    let signed_dst = dst.starts_with('i');

    let width = |t: &str, pointer: u16| {
        if &t[1..] == "size" {
            pointer
        } else {
            t[1..].parse::<u16>().unwrap()
        }
    };

    (!signed || signed_dst)
        && [16, 129]
            .iter()
            .all(|&w| width(src, w) - u16::from(signed) <= width(dst, w) - u16::from(signed_dst))
}

fn pairs(set: &Set) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
    set.iter().copied().filter(|s| *s != "f64").flat_map(|a| {
        set.iter()
            .copied()
            .filter(move |&b| b != a)
            .map(move |b| (a, b))
    })
}

fn conversions(code: &mut String, set: &Set) {
    for (src, dst) in pairs(set) {
        let total = total(src, dst);
        let primitive = if total { "infallible" } else { "primitive" };
        let bound = if total { "infallible" } else { "fallible" };
        writeln!(code, "{primitive}::<{src},{dst}>();").unwrap();

        for family in ["Count", "Point", "Speed", "Area"] {
            if family == "Area" && src == "f32" {
                continue;
            }

            let a = format!("{family}<{src}>");
            let b = format!("{family}<{dst}>");
            writeln!(code, "{bound}::<{a},{b}>();").unwrap();

            if src != "f32" {
                writeln!(
                    code,
                    "let _: fn({a})->Result<{b},sety::Error>=<{a}>::try_cast::<{dst}>;"
                )
                .unwrap();

                if total {
                    writeln!(code, "let _: fn({a})->{b}=<{a}>::cast::<{dst}>;").unwrap();
                }
            }
        }
    }
}

fn declarations(code: &mut String, index: usize, set: &Set, family: bool) {
    let items = set.join(", ");
    let reverse = set.iter().rev().copied().collect::<Vec<_>>().join(", ");

    writeln!(
        code,
        r#"mod m{index} {{
use super::*;
sety::type_set!(pub Set = [{items},]);
sety::type_set!(Reverse = [{reverse}]);
fn equal(x:Set) -> Reverse {{ x }}"#
    )
    .unwrap();

    if family {
        writeln!(
            code,
            r#"use sety::unit::{{Byte,Second}};
#[sety::frame(of = Byte)] pub struct Origin;
#[sety::quantity(unit = Byte, repr = Set)]
pub struct Count<T = {}>(T);
#[sety::position(frame = Origin, delta = Count<D>, repr = inherit)]
pub struct Point<D>(D);
#[sety::quantity(unit = Second, repr = [{reverse}])]
pub struct Time<V>(V);
#[sety::rate(amount = Count<T>, per = Time<T>, repr = inherit)]
pub struct Speed<T>(T);
fn select<T:ReprFor<Count<T>>>(n:T)->Speed<T>{{Speed::new(n)}}
fn position<T:ReprFor<Set>>(x:T)->Point<T>{{Point::new(x)}}
fn value<T:ReprFor<Count>>(x:T)->Count<T>{{Count::new(x)}}"#,
            set[0]
        )
        .unwrap();

        if !set[0].starts_with('f') {
            code.push_str(r#"
#[sety::span(repr = inherit)] pub struct Area<S>(sety::Span<Point<S>>);
fn span<T:sety::Int+ReprFor<Area<T>>>(x:Area<T>)->Point<T>{x.start()}
fn cast<T:sety::Int+ReprFor<Count<T>>,U:sety::Int+ReprFor<Count<U>>>(x:Area<T>)->Result<Area<U>,sety::Error>{x.try_cast()}
"#);
        }
    }

    code.push_str("fn decisions() {\n");

    if family {
        conversions(code, set);
    }

    let selector = if family { "Count" } else { "Set" };

    for t in PRIMITIVES {
        if set.contains(&t) {
            writeln!(code, "admitted::<{selector},{t}>();").unwrap();

            if family {
                for kind in ["Count", "Point", "Speed"] {
                    writeln!(code, "let _ = {kind}::<{t}>::new(0 as {t});").unwrap();
                }
            }
        } else {
            writeln!(code, "<{t} as Excluded<{selector},_>>::check();").unwrap();
        }
    }

    code.push_str("}\n}\n");
}

fn batch(lib: &compiler::Library, sets: &[Set], family: bool) -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let file = tmp.path().join("selection.rs");
    let mut code = String::from(include_str!("../fixtures/contracts/selection.rs"));

    for (i, set) in sets.iter().enumerate() {
        declarations(&mut code, i, set, family);
    }

    let mut cmd = compiler::rustc(lib);

    cmd.arg("--out-dir")
        .arg(tmp.path())
        .args(["--emit=metadata", "--error-format=short"])
        .arg(&file);

    fs::write(&file, &code)?;
    cmd.run()?;

    if !family {
        return Ok(());
    }

    // Each forbidden specialization must fail even without a constructor call.
    let start = code.lines().count() + 1;

    for (i, set) in sets.iter().enumerate() {
        for t in PRIMITIVES {
            if !set.contains(&t) {
                writeln!(code, "fn excluded_{i}_{t}(_:m{i}::Count<{t}>){{}}").unwrap();
            }
        }
    }

    let expected: BTreeSet<_> = (start..=code.lines().count()).collect();
    fs::write(&file, code)?;
    let err = compiler::rejected(&mut cmd)?;
    let lines = error_lines(&err)?;

    ensure!(
        lines == expected,
        "wrong exclusions, differing lines {:?}\n{}",
        lines.symmetric_difference(&expected).collect::<Vec<_>>(),
        err.lines().next().unwrap_or_default()
    );

    Ok(())
}

fn error_lines(err: &str) -> Result<BTreeSet<usize>> {
    let mut lines = BTreeSet::new();

    for line in err.lines().filter(|s| s.contains(": error")) {
        let (location, _) = line
            .split_once(": error[E0277]")
            .with_context(|| format!("unexpected error {line}"))?;

        let row = location.rsplit(':').nth(1).context("missing line number")?;
        lines.insert(row.parse()?);
    }

    Ok(lines)
}

fn sets() -> Vec<Set> {
    let mut sets: Vec<Set> = (1..1 << PRIMITIVES.len())
        .map(|mask| {
            PRIMITIVES
                .iter()
                .enumerate()
                .filter_map(|(i, &name)| (mask & (1 << i) != 0).then_some(name))
                .collect()
        })
        .collect();

    sets.sort_by_key(Vec::len);
    sets
}

pub fn check(jobs: usize, smoke: bool) -> Result<()> {
    let lib = compiler::build("", &[])?;
    let all = sets();
    let families: Vec<_> = all.iter().filter(|s| eligible(s)).cloned().collect();

    ensure!(
        all.len() == 16383
            && families.len() == 192
            && families.iter().map(Vec::len).sum::<usize>() == 772
            && families.iter().flat_map(pairs).count() == 3265,
        "unexpected representation coverage"
    );

    for (mut sets, width, family) in [(all, 128, false), (families, 6, true)] {
        if smoke {
            let mid = sets.len() / 2;
            sets = [&sets[..4], &sets[mid..mid + 4], &sets[sets.len() - 4..]].concat();
        }

        let kind = if family { "family" } else { "set" };
        let batches = sets.len().div_ceil(width);

        // Share the queue so a slow rustc never blocks the other workers.
        let queue = std::sync::Mutex::new(sets.chunks(width).enumerate());

        let completed = std::sync::atomic::AtomicUsize::new(0);

        thread::scope(|scope| {
            let mut threads = Vec::new();

            for _ in 0..jobs.min(batches) {
                threads.push(scope.spawn(|| -> Result<()> {
                    loop {
                        let Some((i, chunk)) = queue.lock().unwrap().next() else {
                            return Ok(());
                        };

                        batch(&lib, chunk, family).with_context(|| {
                            format!("{kind} batch {i}, first set {:?}", chunk[0])
                        })?;

                        let done = completed.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;

                        if done.is_multiple_of(8) || done == batches {
                            println!("{done} of {batches} batches");
                        }
                    }
                }));
            }

            for handle in threads {
                handle.join().unwrap()?;
            }

            Ok::<_, anyhow::Error>(())
        })?;

        if family {
            println!(
                "{} directed pair checks across all eligible kinds",
                sets.iter().flat_map(pairs).count()
            );
        }

        println!(
            "{} {kind} selections, {} decisions",
            sets.len(),
            sets.len() * PRIMITIVES.len()
        );
    }

    Ok(())
}

#[test]
fn inclusion_and_diagnostics() {
    assert!(total("u16", "usize") && total("u8", "i16"));
    assert!(!total("usize", "u128") && !total("i8", "u128") && !total("u16", "isize"));

    assert_eq!(
        error_lines("x.rs:3:8: error[E0277]: example").unwrap(),
        BTreeSet::from([3])
    );

    assert!(error_lines("x.rs:3:8: error[E0308]: example").is_err());
}
