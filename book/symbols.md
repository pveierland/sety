# Symbols and labels

The symbol `KiB` tells the reader that a number counts kibibytes.
The type `Kibi<Byte>` gives that number its meaning even if you never
print it. Formatting a label always keeps the stored number unchanged.

## Read the default symbol

```rust
use sety::{Unit, unit::{Byte, Kibi}};

let symbol = Kibi::<Byte>::SYMBOL.unwrap();
assert_eq!(symbol.prefix(), Some("Ki"));
assert_eq!(symbol.text(), Some("B"));
assert_eq!(symbol.to_string(), "KiB");
```

`Unit::SYMBOL` is optional. An independent unit can supply its own
symbol. Built-in ticks such as byte and minute have familiar names.
A single known prefix on a byte or a named base also has a default.
For example, `Kilo<Message>` prints `kmsg` if `Message` has symbol `msg`.

All equal units share that default. A 4,096-byte page, a compound like
`Per<Byte, Second>`, and an unnamed base have no automatic suffix.
A symbol on a derived declaration gives you a label to select explicitly.

## Choose the spelling for a report

A monitor samples every ten seconds. Preserve that interval in the
column heading and in individual readings. No features are needed.

```rust
use sety::{Quantity, unit::{Factor, Per, Product, Second}};

#[sety::unit(symbol = "msg")]
struct Message;

type Interval = Product<Factor<10>, Second>;
type MessagesPerInterval = Quantity<Per<Message, Interval>, u32>;
let sample = MessagesPerInterval::new(37);
let label = sety::unit_label!(Per<Message, Product<Factor<10>, Second>>);
assert_eq!(label.to_string(), "msg/(10 s)");
assert_eq!(sample.show(label).to_string(), "37 msg/(10 s)");
```

`unit_label!` returns a typed `Spelling<U>`. It keeps the formula you
supply, including products and divisions that cancel in the type.
`symbol()` gives its optional structured symbol. If a necessary name
is absent, the whole suffix disappears. Write the expression inside
the macro when you need its structure. Rust aliases hide the original
spelling.

## Read compound labels

The notation keeps a count separate from the unit's multiplier.
For example, a count of four has the following displays when you pass
each formula to `unit_label!` and use `show`.

| Label formula | Display | How to read it |
| --- | --- | --- |
| `Kibi<Byte>` | `4 KiB` | Four kibibytes |
| `Product<Factor<1024>, Byte>` | `4 (1024 B)` | Four groups of 1,024 bytes |
| `Kibi<Kibi<Byte>>` | `4 MiB` | Adjacent prefixes combine when their product has a known name |
| `Per<Byte, Byte>` | `4 B/B` | The written quotient remains visible |
| `Power<Second, -2>` | `4 1/s²` | Four per second squared |
| `One` | `4` | The identity has no suffix |

Products use `·` and quotients use `/`. Parentheses distinguish a
compound denominator. A prefix on a compound can appear as a numerical
multiplier. A structured identity prints `1` by itself. An explicit
`Name<One>` with text `"1"` keeps that suffix even after a number.

## Supply names yourself

`Name<U>` binds nonempty static text to a unit. The name can also
construct a value with `of`. The type checker ensures the label used
with `show` belongs to the quantity's unit.

```rust
use sety::{Label, Name, Quantity, unit::{Byte, Per, Second}};

let bytes = Name::<Byte>::try_new("bytes").unwrap();
let second = Name::<Second>::try_new("s").unwrap();
type TransferSpeed = Quantity<Per<Byte, Second>, u32>;
let speed = TransferSpeed::new(800);
assert_eq!(speed.show(bytes.per(second)).to_string(), "800 bytes/s");
```

Import `Label` for `times`, `per` and `prefixed::<P>()`. A generic
formatter can accept `impl Label<U = Byte>`. `show` returns a
`Displayed` adapter. Supply grouping in literal names yourself.

`SymbolText::try_new` checks nonempty static text and `as_str` returns it.
`Symbol::try_new` creates a simple name. `Symbol::factor` creates a
numeric coefficient from a [ratio](fractions.md). Only simple names and
simple prefixed names have `text()`, and only the latter have `prefix()`.
Use [formatting](formatting.md) for compound output.
