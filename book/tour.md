# A tour of sety

A sensor log has a 128-byte header. The header says that each record in
this file occupies 40 bytes. Someone asks for records `100..104`. Which
part of the file should you read?

The arithmetic is short. The harder part is keeping track of what each
number means as it passes from the parser to the reader and then to a
cache. With sety you can give each number a Rust type that says what it
measures, how it is stored, and which operations make sense.

We'll locate the records, read them from a cache, and report how fast
the file grows. The examples use the [default build](setup.md).
You can put all the visible Rust blocks in order inside `fn main()`.
To try a single block, use **Show hidden lines** to see the setup it reuses.

## Give each number a job

Start with the two numbers a file read needs. Where does it start?
How many bytes should it return?

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

const HEADER: ByteCount = ByteCount::new(128);
let data_start = FileOffset::from_offset(HEADER);
let next = data_start.checked_add(ByteCount::new(40)).unwrap();

assert_eq!(next, FileOffset::new(168));
assert_eq!(next.checked_distance_from(data_start), Some(ByteCount::new(40)));
```

`Byte` is a **unit**. It defines one step, also called a *tick*.
`ByteCount` is a [**quantity**](quantities.md). It stores how many such steps there are.
`u64` is its **scalar**, the number that occupies memory. The declaration
also works in [constants](constants.md), as `HEADER` illustrates.

`FileOffset` is a **position**. Its **frame** identifies the origin from
which you measure. Here `frame = Self` gives file offsets their own frame,
and we take zero to mean the start of the file. `delta = ByteCount` says
how you can move from one file offset to another.

Moving a position by a count gives a position. Measuring the distance
between two positions gives a count. Rust rejects
`data_start.checked_add(next)` because a second file offset cannot say
how far to move. If you need to describe motion in either direction,
`next.checked_signed_offset_from(data_start)` gives a signed displacement
when the difference fits.

Both declarations create distinct Rust types with the [size, alignment
and ABI](layout.md) of `u64`. You can replace one field at a time. Use `new` when
a parser first knows what a number means, and `raw()` when an outside
API needs the primitive again. Neither operation rescales the number.

## Describe what the file contains

A record index answers “which record?” A record count answers “how
many?” Give both the unit `Record`. The header tells us how to get
from records to bytes, so store that number as a **rate** in bytes
per record.

```rust
# use sety::unit::Byte;
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
#[sety::unit(symbol = "rec")]
struct Record;

#[sety::quantity(unit = Record)]
struct RecordCount(u32);

#[sety::position(frame = Self, delta = RecordCount)]
struct RecordIndex(u32);

#[sety::rate(amount = ByteCount, per = RecordCount)]
struct RecordSize(u64);

let size = RecordSize::new(40);
let bytes = size.checked_apply(RecordCount::new(4)).unwrap();
assert_eq!(bytes, ByteCount::new(160));
assert_eq!(size.to_string(), "40 B/rec");
```

Read `per` as the input and `amount` as the output. `RecordSize` takes
a record count and produces a byte count. It stores only the `u64`
value 40. Another file can use the same type with a different value.

A [rate](rates.md) can also answer the reverse question. If a read
returns 165 bytes, how many whole records arrived? How many bytes
should the reader keep for the next read?

```rust
# use sety::unit::Byte;
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
# #[sety::unit(symbol = "rec")] struct Record;
# #[sety::quantity(unit = Record)] struct RecordCount(u32);
# #[sety::rate(amount = ByteCount, per = RecordCount)] struct RecordSize(u64);
# let size = RecordSize::new(40);
let received = ByteCount::new(165);
let (complete, tail) = size.checked_inverse_split(received).unwrap();
assert_eq!(complete, RecordCount::new(4));
assert_eq!(tail, ByteCount::new(5));
```

The [built-in catalog](catalog.md) is a convenience. Your units work in
the same expressions and conversions. To share `Record` across crates,
[export the declaration](vocabulary.md). A second declaration would
introduce a different unit even if its symbol were also `rec`.

If only one quantity needs a new unit, `#[sety::quantity(unit = Self)]`
introduces both together. A separate `Record` is useful here because
we'll also measure records per second.

## Turn a request into a file region

Rust's `start..end` syntax works with typed positions. An ordinary
[range](ranges.md) can have its endpoints backwards. A **span** checks
their order at construction and keeps them together. It includes the
start and excludes the end, so `100..104` covers four records. Equal
endpoints give an empty span.

```rust
# use sety::unit::Byte;
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
# #[sety::position(frame = Self, delta = ByteCount)] struct FileOffset(u64);
# #[sety::unit(symbol = "rec")] struct Record;
# #[sety::quantity(unit = Record)] struct RecordCount(u32);
# #[sety::position(frame = Self, delta = RecordCount)] struct RecordIndex(u32);
# #[sety::rate(amount = ByteCount, per = RecordCount)] struct RecordSize(u64);
# let data_start = FileOffset::new(128);
# let size = RecordSize::new(40);
#[sety::span]
struct FileRegion(sety::Span<FileOffset>);

fn locate(
    data: FileRegion,
    records: sety::Span<RecordIndex>,
    size: RecordSize,
) -> Option<FileRegion> {
    if size.is_zero() {
        return None;
    }
    let skip = size.checked_apply(records.start().offset())?;
    let start = data.start().checked_add(skip)?;
    let bytes = size.checked_apply(records.len())?;
    let region = FileRegion::try_from_start_len(start, bytes).ok()?;
    data.contains_span(region).then_some(region)
}

let file_size = ByteCount::new(12_128);
let eof = FileOffset::from_offset(file_size);
let data = FileRegion::try_new(data_start..eof).unwrap();

let indices = RecordIndex::new(100)..RecordIndex::new(104);
let request = sety::Span::try_new(indices).unwrap();
let region = locate(data, request, size).unwrap();

assert_eq!(region.raw_range(), 4128..4288);
assert_eq!(region.len(), ByteCount::new(160));
assert!(!region.contains(region.end()));

let short = FileRegion::try_new(data_start..FileOffset::new(4287)).unwrap();
assert!(locate(short, request, size).is_none());
assert!(locate(data, request, RecordSize::ZERO).is_none());
```

`records.start()` is an index. Calling `offset()` asks how many records
precede it, measured from record zero. Skipping those 100 records moves
us 4,000 bytes past the header. The next four records occupy 160 bytes.

The input uses `Span<RecordIndex>` directly. The output gives
`Span<FileOffset>` a name of its own. Both store two endpoints. You
can [split a span or walk its chunks](traversal.md), find an intersection,
or check whether one [span](spans.md) contains another.

### Decide which failures matter

The types prevent a mix-up between records and bytes. The reader still
has to check the numbers. The last two assertions cover a file that
ends one byte too soon and a header that claims a record size of zero.

| What the caller needs | Example | Outcome |
| --- | --- | --- |
| Can this move succeed? | `start.checked_add(bytes)` | `Option<FileOffset>` |
| Why did construction fail? | `FileRegion::try_new(start..end)` | `Result<FileRegion, sety::Error>` |
| How much room remains, with a minimum of zero? | `capacity.saturating_sub(used)` | `ByteCount` |

`locate` uses `?` to stop at the first failed calculation. Its caller
needs either a region or `None`, so `.ok()` discards the constructor's
error. A parser that needs to explain a bad input can keep the
[error](errors.md), such as `Error::Reversed` for backwards endpoints.
The examples unwrap answers we know from the given numbers.

Declared types offer [named arithmetic](arithmetic.md) by default. You
can [enable operators](customization.md) such as `+` with `ops = add`. Integer
operators panic on overflow even in release builds. Use checked methods
when the input can exceed the range.

## Read just the requested bytes from a page

Suppose the cache reads 4,096-byte pages. The page size is fixed by the
cache design. We can express that relationship once as a [derived
unit](units.md). Every `Page` is exactly 4,096 bytes, even when the
record size varies.

```rust
# use sety::unit::Byte;
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
# #[sety::position(frame = Self, delta = ByteCount)] struct FileOffset(u64);
# #[sety::span] struct FileRegion(sety::Span<FileOffset>);
# let region = FileRegion::try_new(FileOffset::new(4128)..FileOffset::new(4288)).unwrap();
use sety::convert::ConvertExt;

#[sety::unit(of = Byte, factor(4096))]
struct Page;

#[sety::quantity(unit = Page)]
struct PageCount(u32);

let page_size: ByteCount = PageCount::ONE.total_into();
let read = region.checked_align_outer(page_size).unwrap();
assert_eq!(read.raw_range(), 4096..8192);
assert_eq!(read.relative_range(region), Some(32..192));
```

`ConvertExt` lets the destination type select the conversion. Here
`total_into` turns one page into a byte count. [Aligning](grids.md)
the region with `checked_align_outer` moves the start down and the end up to page
boundaries. `relative_range` checks containment and gives ordinary
`usize` indices into the read buffer. Notice that the file offset 4,128
and the buffer offset 32 refer to the same byte.

If the cache serves many requests, give the buffer its file coordinates
once with a [window](windows.md). Then pass the original region directly.

```rust
# use sety::unit::Byte;
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
# #[sety::position(frame = Self, delta = ByteCount)] struct FileOffset(u64);
# #[sety::span] struct FileRegion(sety::Span<FileOffset>);
# let read = FileRegion::try_new(FileOffset::new(4096)..FileOffset::new(8192)).unwrap();
# let region = FileRegion::try_new(FileOffset::new(4128)..FileOffset::new(4288)).unwrap();
use sety::index::Window;

let mut buffer = [0_u8; 4096];
buffer[32..36].copy_from_slice(b"TEMP");
let cached = Window::try_at(read.start(), &buffer).unwrap();

let selected = cached.get(region).unwrap();
assert_eq!(selected.len(), 160);
assert_eq!(&selected[..4], b"TEMP");
assert!(cached.get(FileOffset::new(4095)).is_none());
```

`get` checks the actual slice. A short read can leave a request outside
it. Use only the bytes that arrived when constructing the window.
`WindowMut` supports the same coordinates for writes. For a whole
collection starting at zero, [typed slice indices](indexing.md) can
also tie the index to the type of element in the collection.

For a separate buffer coordinate, declaring `BufferOffset` with its
own `frame = Self` prevents mixing it with `FileOffset`. To [change
frames](positions.md), supply an anchor such as the file offset of
the first buffered byte. Your application still tracks which file the
buffer belongs to.

## Decode a record from the cache

The first record we selected starts with the four bytes `TEMP`. The
format uses binary tags to identify channels. A user interface displays
a UTF-8 name for each known tag. Give both borrowed values a type.

```rust
# let selected = &b"TEMP"[..];
#[sety::byte_string]
struct RecordTag([u8]);

#[sety::text]
struct ChannelName(str);

fn channel_for(tag: &RecordTag) -> Option<&'static ChannelName> {
    match tag.as_bytes() {
        b"TEMP" => Some(ChannelName::from_str("temperature")),
        b"PRES" => Some(ChannelName::from_str("pressure")),
        _ => None,
    }
}

let tag = RecordTag::from_bytes(selected.get(..4).unwrap());
let channel = channel_for(tag).unwrap();
assert_eq!(channel.as_str(), "temperature");
```

These are [views](strings.md). Borrowing them needs no allocation.
A byte string accepts arbitrary bytes. A text view keeps Rust's UTF-8
guarantee. If a format forbids empty names, add a [validator](validation.md)
and use `try_from_str` at the input boundary. Downstream functions can
then rely on that check. With `alloc` you can also give a view an owner
such as a `String` or `Vec<u8>`.

## Choose what to do with a partial page

Our 12,128-byte file holds a 128-byte header and 300 records. How many
pages should the cache reserve for the whole file?

```rust
# use sety::{convert::ConvertExt, unit::Byte};
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
# #[sety::unit(of = Byte, factor(4096))] struct Page;
# #[sety::quantity(unit = Page)] struct PageCount(u32);
# let file_size = ByteCount::new(12_128);
use sety::{Error, Rounding};

assert_eq!(file_size.try_exact_into::<PageCount>(), Err(Error::Inexact));

let pages: PageCount = file_size.try_round_into(Rounding::Ceil).unwrap();
let capacity: ByteCount = pages.total_into();
assert_eq!(pages, PageCount::new(3));
assert_eq!(capacity.checked_sub(file_size), Some(ByteCount::new(160)));
```

[Changing units](conversions.md) preserves the measurement when the
destination can express it exactly. Here the file ends partway through
the third page. `try_exact_into` rejects the partial page. `Ceil` reserves
enough space. `Floor` would count only full pages. To keep both parts,
`file_size.split::<Page>()` gives two pages and 3,936 bytes.

The reverse direction uses `total_into`. Sety can prove at compile
time that every `u32` page count converts exactly to a `u64` byte count.
A fallible conversion checks the particular value and can report
`Error::Overflow` if the result is too large.

The same [rounding choices](rounding.md) apply to arithmetic. For
example, `file_size.checked_div(3, Rounding::Ceil)` divides the bytes
into three shares and gives the size needed for the largest one.
Use [`checked_scale`](fractions.md) with `sety::numerator(3).over(4)`
to take three quarters in one operation with a single rounding step.

## Keep the meaning when a field changes width

An older version of the file format stores the payload size in a
`u32`. New files allow a `u64`. Both fields count bytes. A
[representation family](families.md) covers the two versions.

```rust
# use sety::unit::Byte;
#[sety::quantity(unit = Byte, repr = [u32, u64])]
struct PayloadBytes<T = u64>(T);

let old = PayloadBytes::new(12_000_u32);
let current: PayloadBytes = old.cast();
assert_eq!(current.raw(), 12_000_u64);
assert_eq!(current.try_cast::<u32>(), Ok(old));
assert!(PayloadBytes::new(1_u64 << 32).try_cast::<u32>().is_err());
```

The default `T = u64` means `PayloadBytes` in the type annotation
selects `PayloadBytes<u64>`. It remains distinct from `ByteCount` even
though both count bytes in a `u64`. This lets the writer require a
payload size where passing the entire file size would be a bug.

A [cast](casts.md) keeps the unit and role. `cast` works when every
source value fits. `try_cast` checks the value in hand. These integer
families also support Rust's `From` and `TryFrom` by default.

Related declarations can use `repr = inherit` to follow a partner's
selection. If several independent fields follow one rule, name a
[type set](sets.md) with `sety::type_set!(FileWidths = [u32, u64]);`
and use `repr = FileWidths`. In generic code, `T: sety::ReprFor<FileWidths>`
expresses membership in that set.

## Combine measurements

Suppose the recorder produces 150 records per second. At 40 bytes per
record, how quickly does the payload grow?

```rust
# use sety::unit::Byte;
# #[sety::quantity(unit = Byte)] struct ByteCount(u64);
# #[sety::unit(symbol = "rec")] struct Record;
# #[sety::quantity(unit = Record)] struct RecordCount(u32);
# #[sety::rate(amount = ByteCount, per = RecordCount)] struct RecordSize(u64);
# let size = RecordSize::new(40);
use sety::{Rate, unit::{Kibi, Second}};

type RecordsPerSecond = Rate<Record, Second, u32>;
type BytesPerSecond = Rate<Byte, Second, u64>;

let pace = RecordsPerSecond::new(150);
let growth: BytesPerSecond = size.into_core().checked_compose(pace).unwrap();
assert_eq!(growth.to_string(), "6000 B/s");

let report = growth.approx_to_f64().approx_to::<Kibi<Byte>, Second>();
assert_eq!(format!("{report:.2}"), "5.86 KiB/s");
```

Sety provides [core types](core.md) you can use without optional
features. For example, `ByteCount` wraps the same measurement as
`Quantity<Byte, u64>`. `Rate` names both units and the scalar.

A Rust `type` alias gives an existing type another spelling. A
`#[sety::rate]` declaration creates a distinct type and fixes the
exact quantities it accepts and returns. `into_core()` lets a declared
value use the general operations. `from_core()` restores a compatible
declared type. Both preserve the number and its units.

For the report, `approx_to_f64` converts the integer to a
[floating-point number](floats.md). `approx_to` then expresses the rate
in kibibytes per second. `Kibi<Byte>` is 1,024 bytes. `Kilo<Byte>` is
1,000. Keep the exact count for file calculations, since floating-point
operations can lose precision.

The [format string](formatting.md) rounds the displayed number to two
decimal places. A [symbol or label](symbols.md) only changes the spelling.
The conversion is what makes `5.86 KiB/s` a useful rendering of `6000 B/s`.

In the [composition](composition.md), `pace` produces records and `size`
consumes them. The result is bytes per second. The [unit expression](algebra.md)
for the calculation reads as bytes per record times records per second.

```rust
# use sety::unit::{Byte, Second};
# #[sety::unit(symbol = "rec")] struct Record;
# type BytesPerSecond = sety::Rate<Byte, Second, u64>;
# let growth = BytesPerSecond::new(6000);
use sety::{Quantity, unit::{Per, Product}};

type PayloadGrowth = Product<Per<Byte, Record>, Per<Record, Second>>;

let measured: Quantity<PayloadGrowth, u64> = growth.into_quantity();
let same: Quantity<Per<Byte, Second>, u64> = measured;
assert_eq!(same.raw(), 6000);
```

`Record` cancels. The last assignment works because both formulas give
the same Rust type. Keep a rate when you need to apply or invert the
mapping. Use a quantity with a compound unit when the resulting
measurement is what matters.

## Read the types at a glance

| What you know | How the reader expresses it |
| --- | --- |
| The file has a 128-byte header | `ByteCount` measures an amount |
| The data starts at byte 128 | `FileOffset` places it relative to an origin |
| Each record occupies 40 bytes in this file | `RecordSize` stores a relationship read from the header |
| The request covers bytes 4,128 through 4,287 | `FileRegion` keeps the endpoints ordered |
| A cache page always holds 4,096 bytes | `Page` fixes a relationship in the unit itself |
| A payload size may use either of two widths | `PayloadBytes<T>` keeps one role across representations |
| A channel name is UTF-8 | `ChannelName` gives borrowed text a role |
| The payload grows by 6,000 bytes each second | `BytesPerSecond` combines two rates |

To introduce sety into an existing program, look for a function that
takes two numbers of the same primitive type. Give those arguments
names that would make a swapped call obvious. Declare the types next
to each other, let Rust find the callers, and keep the conversion to
raw values at the edges of the program.
