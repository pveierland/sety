# Units and ticks

A **unit** tells you what one step of a quantity means. One step is
also called a **tick**. For a `ByteCount` measured in `Byte`, adding one
increases the count by eight bits.

The [built-in units](catalog.md) are conveniences. Your own units work
in the same quantities, rates, products and conversions.

## Count something new

Suppose a network monitor reports both messages and packets. Use `unit`
to name the things being counted and `quantity` to choose how to store
each count.

```rust
#[sety::unit(symbol = "msg")]
struct Message;

#[sety::quantity(unit = Message)]
struct MessageCount(u32);

#[sety::unit(symbol = "pkt")]
struct Packet;

#[sety::quantity(unit = Packet)]
struct PacketCount(u32);

let received = PacketCount::new(80);
let decoded = MessageCount::new(123);
assert_eq!(received.to_string(), "80 pkt");
assert_eq!(decoded.to_string(), "123 msg");
```

`Message` and `Packet` each introduce a **dimension**, a distinct kind
of measurement. Rust rejects adding the two counts. If the number of
messages per packet varies, record the relationship as data, for example
a [rate](rates.md).

When a unit belongs to just one count, a single declaration can introduce
both. For example, `#[sety::quantity(unit = Self)] struct RetryCount(u32);`
gives retries their own unit. A separate `Message` is useful when you also
need [bytes per message](algebra.md).

## Give an existing measurement a different tick

Suppose each page in an on-disk format is exactly 4,096 bytes. This fixed
relationship belongs in the unit itself.

```rust
use sety::{convert::ConvertExt, unit::Byte};

#[sety::unit(of = Byte, factor(4096), symbol = "pg")]
struct Page;

#[sety::quantity(unit = Page)]
struct PageCount(u32);

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

let pages = PageCount::new(3);
let size: ByteCount = pages.total_into();
assert_eq!(size.raw(), 12_288);
assert_eq!(pages.into_core().show(Page).to_string(), "3 pg");
```

`Page` and `Byte` measure the same dimension. `total_into` changes the
count to preserve the amount of data. The `u64` destination can hold the
byte count of every possible `u32` page count.

`of` accepts any unit, including a [compound unit](algebra.md).
`factor(n, d)` multiplies its tick by the positive fraction `n/d`.
Omitting the denominator gives an integer multiplier. Omitting the factor
keeps the same tick. A derived unit is a type alias, so equal ticks of the
same dimension are interchangeable. Its `symbol` gives an explicit
[label](symbols.md). `into_core` lets the example use the core formatter.

You can also use these units [directly with core types](core.md).

## Share a vocabulary

Put declarations in a module and export the ones other crates should use.
Import the original unit to share its identity. Declaring another `Message`
creates a separate unit, even with the same symbol. A unit declaration
uses unit-struct syntax and produces an alias. Leave `derive` and `repr` off it.

Sety sorts independent units so products have one spelling internally.
By default the ordering uses package name and version when available,
crate and module path, and the unit name. A rename at the import site
doesn't affect it. If two distinct units collide when combined, give
one declaration a unique scope, for example
`#[sety::unit(namespace = "telemetry.v2")]`. This changes ordering only.
It cannot make separately declared units equal.

## Associate a unit with a stored item

Use `#[sety::unit(element = Record)] struct RecordSlot;` for a unit
that identifies the model `Record` to [slice indexing](indexing.md).
`sety::Element<Record>` is a ready-made choice. Both implement
`ElementUnit`, whose `Element` is the model type.

A generic base can track one model per instantiation.

```rust
use core::marker::PhantomData;

#[sety::unit(element = T)]
struct Slot<T: 'static>(PhantomData<fn(T) -> T>);

struct LogEntry;

#[sety::quantity(unit = Slot<LogEntry>)]
struct EntryCount(u32);

let entries = EntryCount::new(18);
assert_eq!(entries.raw(), 18);
```

Keep that one private marker field and the single `'static` bound. The
function type keeps the parameter invariant. The only unit options here
are `element = T` and `namespace`, plus the [crate path](declarations.md).
A generic base has no default symbol.

Two different `Element<T>` models share one ordering slot. So do two
instantiations of the same generic base. If both need to appear in a
single unit product or quotient, give each model a separate named base
with `element`. A rate can hold separate endpoints without combining them.
