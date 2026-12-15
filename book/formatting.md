# Formatting values

Sety works with Rust's formatting macros and `core::fmt::Write`. The
library can write into an existing buffer without allocating. Use
`format!` in an application when you want an owned string.

```rust
use sety::unit::{Byte, Mebi, Second};

#[sety::quantity(unit = Byte, format(numeric = core))]
struct ByteCount(u32);

#[sety::quantity(unit = Mebi<Byte>)]
struct Mebibytes(f64);

#[sety::quantity(unit = Second)]
struct Seconds(f64);

#[sety::rate(amount = Mebibytes, per = Seconds)]
struct TransferSpeed(f64);

let limit = ByteCount::new(4096);
let speed = TransferSpeed::new(12.5);
assert_eq!(format!("{limit:#x}"), "0x1000 B");
assert_eq!(format!("{speed:.2}"), "12.50 MiB/s");
assert_eq!(format!("{limit:<8}"), "4096 B  ");
```

`format(numeric = core)` keeps the byte symbol even in hexadecimal.
Without that option, `format!("{limit:#x}")` would produce `0x1000`.

## What appears by default?

| Value | `Display` |
| --- | --- |
| Quantity | Number and its [default symbol](symbols.md), if present |
| Position | Bare coordinate |
| Span | Bare endpoints, as in `[12, 32)` |
| Rate | Number and ordered endpoint symbols, such as `B/s`. Both symbols must exist |

A rate can print `B/B` because it retains its two endpoints. A quantity
in `Per<Byte, Byte>` has reduced to `One` and displays only the number.
For a particular report, use a [typed label](symbols.md). For a new
tick, [convert the value](conversions.md) before displaying it.

## Flags and numeric formats

Width, fill and alignment apply to the whole decorated field. The default
alignment is right. Precision and sign apply to the number, or to both
span endpoints. Zero padding follows the sign and radix prefix. Spans
ignore the zero flag.

Core integer values support binary, octal and both hex cases. Floats
support both exponent formats. The same suffix rules apply. A
[declared type](customization.md) defaults to bare numbers for these
formats and core output for `Display`. Spans have no numeric formats. For a particular formula, see
[compound labels](symbols.md#read-compound-labels).

A standalone `Symbol` aligns left and accepts a precision in characters.
A standalone `Ratio` aligns right and always shows the complete reduced
fraction or integer. An explicit coefficient in a quantity label uses
parentheses, as in `4 (1024 B)`.

## Diagnostics

`Debug` on core values identifies their kind, unit, scalar and any frame.
For example, `Quantity<Byte, u32>(4096)` describes the stored number
regardless of the display label. Declared types show their own name.
Use [Serde](serde.md) for stable records. Diagnostic names and punctuation
may change.
