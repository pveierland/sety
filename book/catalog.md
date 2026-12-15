# Built-in units and prefixes

Use `sety::unit` for complete units and `sety::prefix` for multipliers
you can apply to a unit. The catalog is open to your own vocabulary. A
[unit you define](units.md) can take a built-in prefix, and a prefix you
define can scale a built-in unit.

## Choose the right multiplier

A kilobyte is 1,000 bytes. A kibibyte is 1,024 bytes. The difference
adds up when you compare an advertised size with a memory allocation.

```rust
use sety::{convert::ConvertExt, unit::{Byte, Kibi, Kilo}};

#[sety::quantity(unit = Kilo<Byte>)]
struct Kilobytes(u16);

#[sety::quantity(unit = Kibi<Byte>)]
struct Kibibytes(u16);

#[sety::quantity(unit = Byte)]
struct ByteCount(u32);

let advertised: ByteCount = Kilobytes::new(64).total_into();
let allocated: ByteCount = Kibibytes::new(64).total_into();
assert_eq!(allocated.checked_sub(advertised), Some(ByteCount::new(1536)));
```

## Unit names

| Unit | One tick | Symbol |
| --- | --- | --- |
| `Bit` | Base of information | bit |
| `Byte` | 8 bits | B |
| `Second` | Base of time | s |
| `Minute` | 60 seconds | min |
| `Hour` | 3,600 seconds | h |
| `Day` | 86,400 seconds | d |
| `One` | Dimensionless identity | No suffix |

`Day` is a fixed duration. Calendar dates and changes of local time require
a calendar library.

## Prefix names

The names in the table work in both modules. `unit::Kibi<Byte>` is
shorthand for `unit::Prefixed<prefix::Kibi, Byte>`.

| Decimal multiple | Factor | Decimal fraction | Factor | Binary multiple | Factor |
| --- | --- | --- | --- | --- | --- |
| `Kilo` k | 10³ | `Milli` m | 10⁻³ | `Kibi` Ki | 2¹⁰ |
| `Mega` M | 10⁶ | `Micro` µ | 10⁻⁶ | `Mebi` Mi | 2²⁰ |
| `Giga` G | 10⁹ | `Nano` n | 10⁻⁹ | `Gibi` Gi | 2³⁰ |
| `Tera` T | 10¹² | `Pico` p | 10⁻¹² | `Tebi` Ti | 2⁴⁰ |
| `Peta` P | 10¹⁵ | `Femto` f | 10⁻¹⁵ | `Pebi` Pi | 2⁵⁰ |
| `Exa` E | 10¹⁸ | `Atto` a | 10⁻¹⁸ | `Exbi` Ei | 2⁶⁰ |

## Add a prefix

For example, a lab may record time in centiseconds and distance in
centimeters. Declare the shared prefix once.

```rust
use sety::{convert::ConvertExt, unit::{Milli, Prefixed, Second}};

#[sety::prefix(symbol = "c", factor(1, 100))]
struct Centi;

#[sety::unit(symbol = "m")]
struct Meter;

type Centimeter = Prefixed<Centi, Meter>;
type Centisecond = Prefixed<Centi, Second>;

#[sety::quantity(unit = Centisecond)]
struct Exposure(u16);

#[sety::quantity(unit = Milli<Second>)]
struct Milliseconds(u32);

#[sety::quantity(unit = Centimeter)]
struct SampleWidth(u32);

let delay: Milliseconds = Exposure::new(15).total_into();
assert_eq!(delay, Milliseconds::new(150));

let width = SampleWidth::new(42);
let label = sety::unit_label!(Prefixed<Centi, Meter>);
assert_eq!(width.into_core().show(label).to_string(), "42 cm");
```

You can also implement `sety::Prefix` directly.
Its associated `Factor` is a dimensionless unit and `TEXT` is nonempty
`SymbolText`. The factor determines the tick. The text controls the
[explicit spelling](symbols.md). Defining a prefix never changes how
another crate's equal unit prints by default.
