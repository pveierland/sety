# Declaring related types

A file format can define its own units and use them alongside `Byte`.
You can describe the whole format in one place. Each
value declaration creates a Rust type you own. You can add methods,
implement traits and expose it in another crate's API.

## Locate a record in a file

An index entry gives a file offset and a record count. The file format
sets the number of bytes per record at runtime. Declare those three inputs
and the region they describe.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::unit(symbol = "records")]
struct Record;

#[sety::quantity(unit = Record)]
struct RecordCount(u32);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

#[sety::rate(amount = ByteCount, per = RecordCount)]
struct RecordSize(u64);

#[sety::span]
struct RecordRegion(sety::Span<FileOffset>);

fn locate(start: FileOffset, count: RecordCount, size: RecordSize)
    -> Option<RecordRegion>
{
    let bytes = size.checked_apply(count)?;
    RecordRegion::try_from_start_len(start, bytes).ok()
}

let region = locate(FileOffset::new(128), RecordCount::new(3), RecordSize::new(40));
assert_eq!(region.unwrap().raw_range(), 128..248);
```

The fields tell you exactly what is stored. `RecordSize` contains one
`u64`. Its basis is a `RecordCount`, so passing a `ByteCount` to
`checked_apply` fails at compile time. The span constructor separately
checks whether the exclusive file offset fits.

## Choose the links

| Declaration | Required information |
| --- | --- |
| `unit` | Give a thing its own [unit](units.md) or use `of = U` to derive a new tick |
| `quantity` | `unit = U` names the unit being counted |
| `position` | `frame = F` identifies the origin. `delta = D` names the quantity that can move it |
| `rate` | `amount = A` names the output quantity. `per = B` names the input quantity |
| `span` | The field is `sety::Span<P>` for an integer position `P` |

If `RecordCount` is the only place you need `Record`, combine the two
declarations with `#[sety::quantity(unit = Self, symbol = "records")]`.
The quantity then introduces its own independent unit. Only
this form takes `symbol` and `namespace` on the quantity. Refer to that
unit in other declarations as `<RecordCount as sety::value::Affine>::Unit`
or give the projection an alias. Declare a [separate unit](units.md)
when many roles should count the same thing.

A fixed position can use `frame = Self`. To share a frame, use
`#[sety::frame(of = Byte)] struct File;` and `frame = File`. A generic
frame takes the same [invariant marker field](units.md#associate-a-unit-with-a-stored-item)
as a generic unit and requires `of = U`. Its unit can depend on the model.

## Declare the field once

Use a tuple struct with one private field. A fixed scalar can be a primitive
or a type alias such as `type FileWord = u64;`. The field already selects
the representation. Use `repr` only for a [generic family](families.md).
For a span keep `Span<P>` visible in the field path so the macro can read P.

Put the sety attribute before derives and their helper attributes.
Write each key once. Group related choices, for example
`format(display = raw, numeric = raw)`. The [generation options](customization.md)
control operators, data traits and formatting. An optional
[`index(element = E)`](indexing.md#direct-brackets) adds slice operators.

## Library paths and visibility

Keep partners visible wherever your public type exposes them. You may
import an attribute and use it by its short name. Generated references
default to `::sety`. If Cargo names the dependency `units`, use
`#[units::quantity(unit = units::unit::Byte, crate_path = ::units)]`.
Every declaration attribute accepts `crate_path`.

Use paths for referenced types. If a unit needs a type macro such as
`factor!`, define an alias first. The expression macros and `type_set!`
resolve their own library paths.

For text and bytes use [string declarations](strings.md), which support
borrowed views and content checks.
