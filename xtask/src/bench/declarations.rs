use super::{
    Comparison,
    incremental::{legacy, time_edits},
    order,
};
use anyhow::Result;
use clap::ValueEnum;
use serde_json::json;
use std::num::NonZeroUsize;

#[derive(Clone, Copy, ValueEnum, PartialEq)]
pub enum Kind {
    Quantity,
    Position,
    Span,
    Rate,
    View,
    Owned,
    Shared,
    Checked,
}

const LENGTH: &str = "#[sety::quantity(unit = Byte)] pub struct Length(u64);\n";
const FRAME: &str = "#[sety::frame(of = Byte)] pub struct Origin;\n";
const POINT: &str = "#[sety::position(frame = Origin, delta = Length)] pub struct Point(u64);\n";
const COUNT: &str = "#[sety::quantity(unit = Second)] pub struct Count(u32);\n";

impl Kind {
    fn string(self) -> bool {
        matches!(
            self,
            Self::View | Self::Owned | Self::Shared | Self::Checked
        )
    }

    fn sources(self, count: usize) -> [String; 3] {
        let mut code = String::from("#![no_std]\n");

        if self.string() {
            if self != Self::View {
                code.push_str("extern crate alloc;\nuse alloc::vec::Vec;\n");
            }

            if self == Self::Checked {
                code.push_str("fn validate(x:&[u8])->Result<(),sety::Error> {\n    if x.contains(&0) { Err(sety::Error::InvalidValue) } else { Ok(()) }\n}\n");
            }
        } else {
            code.push_str("#[allow(unused_imports)] use sety::unit::{Byte,Second};\n");

            if self != Self::Quantity {
                code.push_str(LENGTH);
            }

            if matches!(self, Self::Position | Self::Span) {
                code.push_str(FRAME);
            }

            if self == Self::Span {
                code.push_str(POINT);
            }

            if self == Self::Rate {
                code.push_str(COUNT);
            }
        }

        let template = match self {
            Self::Quantity => "#[sety::quantity(unit = Byte)] pub struct Item$(u64);",
            Self::Position => {
                "#[sety::position(frame = Origin, delta = Length)] pub struct Item$(u64);\n"
            }
            Self::Span => "#[sety::span] pub struct Item$(sety::Span<Point>);",
            Self::Rate => "#[sety::rate(amount = Length, per = Count)] pub struct Item$(u64);",
            Self::View => "#[sety::byte_string] pub struct Item$([u8]);",
            Self::Owned => "#[sety::byte_string(view = View$)] pub struct Item$(Vec<u8>);",
            Self::Shared => "#[sety::byte_string] pub struct Item$<S:?Sized=Vec<u8>>(S);",
            Self::Checked => {
                "#[sety::byte_string(validate = validate)] pub struct Item$<S:?Sized=Vec<u8>>(S);"
            }
        };

        for i in 0..count {
            code.push_str(&template.replace('$', &i.to_string()));
            code.push('\n');
        }

        let (domain, read) = if self.string() {
            ("&Item0", "byte_count().raw() as u64")
        } else if self == Self::Span {
            ("Item0", "start().raw()")
        } else {
            ("Item0", "raw()")
        };

        code.push_str(&format!(
            "pub fn consume(x:{domain}) -> u64 {{ (x.{read}).wrapping_add(1) }}\n"
        ));

        let edit = code.replace("wrapping_add(1)", "wrapping_add(2)");
        let declaration = edit.replace(&format!("Item{}", count - 1), "Renamed");
        [code, edit, declaration]
    }
}

pub(super) fn measure(run: &Comparison, counts: &[NonZeroUsize], kinds: &[Kind]) -> Result<()> {
    let libs = run.libraries()?;

    let kinds = if kinds.is_empty() {
        Kind::value_variants()
    } else {
        kinds
    };

    for count in counts {
        let count = count.get();

        for &kind in kinds {
            if kind.string() && count > 100 {
                continue;
            }

            for sample in 0..run.samples.get() {
                for (build, lib) in order(&libs, sample) {
                    let mut sources = kind.sources(count);

                    if *build == "previous" {
                        // The previous library predates string declarations.
                        if kind.string() {
                            continue;
                        }

                        sources = sources.map(|s| legacy(&s));
                    }

                    let prerequisites = sources[0].matches("#[sety::").count() - count;

                    let mut row = json!({
                        "kind": kind.to_possible_value().unwrap().get_name(),
                        "count": count,
                        "build": build,
                        "sample": sample,
                        "prerequisites": prerequisites,
                    });

                    time_edits(lib, sources, None, &mut row)?;
                    println!("{row}");
                }
            }
        }
    }

    Ok(())
}
