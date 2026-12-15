# Combining quantities and rates

A traffic monitor observes 70 messages in ten seconds. Each message
occupies 40 bytes on the wire. What byte rate should it report?

Declare the quantities first. Then read each rate as a
mapping. `MessageSize` turns a message count into a byte count.

```rust
use sety::{ops::checked_compose, unit::{Byte, Factor, Product, Second}};

type Interval = Product<Factor<10>, Second>;

#[sety::quantity(unit = Byte)]
struct ByteCount(u32);

#[sety::quantity(unit = Self)]
struct MessageCount(u16);

#[sety::quantity(unit = Interval)]
struct IntervalCount(u16);

#[sety::rate(amount = ByteCount, per = MessageCount)]
struct MessageSize(u32);

#[sety::rate(amount = MessageCount, per = IntervalCount)]
struct MessagesPerInterval(u16);

#[sety::rate(amount = ByteCount, per = IntervalCount)]
struct BytesPerInterval(u32);

let size = MessageSize::new(40);
let traffic = MessagesPerInterval::new(70);
let bytes: BytesPerInterval = checked_compose(size, traffic).unwrap();
assert_eq!(bytes, BytesPerInterval::new(2800));

let per_second = bytes.into_core().try_rescale::<Byte, Second, u32>().unwrap();
assert_eq!(per_second.raw(), 280);
```

`checked_compose` chains two mappings. The inner rate produces messages.
The outer rate consumes them. The resulting rate keeps bytes and the
ten-second interval. `try_rescale` changes the basis to one second.

The remaining examples use [aliases for core types](core.md). Use
`into_core()` to call the same methods on values you declare.

## Multiply or divide measurements

`checked_product` on two integer quantities multiplies both the numbers
and the [units](algebra.md). On two rates it multiplies their quotient
units and returns a quantity. The integer result keeps the left scalar.
A result too large for that scalar gives `None`.

Use `try_quotient` to divide two quantities exactly. Use
`try_round_quotient` to decide what to do with a remainder.

```rust
use sety::{Quantity, Rounding, unit::{Byte, Per}};

#[sety::unit]
struct Record;

type ByteCount = Quantity<Byte, u64>;
type RecordCount = Quantity<Record, u32>;
type AverageSize = Quantity<Per<Byte, Record>, u64>;

let payload = ByteCount::new(100);
let rows = RecordCount::new(3);
let estimate: AverageSize = payload.try_round_quotient(rows, Rounding::Ceil).unwrap();
assert_eq!(estimate.raw(), 34);
```

These divisions report `ZeroDivisor` for zero input, `Inexact` for a
fraction in exact mode, or `Overflow` for an answer outside the left
scalar. A rounded average does not bound every individual record.

## Change a tick during a calculation

A link carries 1,500 bytes per second. A sample lasts 20 milliseconds.
Converting the sample to whole seconds first would lose the measurement.

```rust
use sety::{Quantity, Rate, unit::{Byte, Milli, Second}};

type LinkSpeed = Rate<Byte, Second, u64>;
type Milliseconds = Quantity<Milli<Second>, u32>;

let link = LinkSpeed::new(1500);
let elapsed = Milliseconds::new(20);
let sent = link.try_apply_from(elapsed).unwrap();
assert_eq!(sent.raw(), 30);
```

The following pairs combine the scale change with the arithmetic. The
rounded forms take a final [rounding mode](rounding.md).

| Task | Exact | Round once |
| --- | --- | --- |
| Apply to a count in a different tick | `try_apply_from` | `try_round_apply_from` |
| Recover a count in a chosen tick | `try_inverse_to` | `try_round_inverse_to` |
| Chain rates whose middle ticks differ | `try_compose_from` | `try_round_compose_from` |
| Change one or both endpoint ticks and the scalar | `try_rescale` | `try_round_rescale` |

Corresponding dimensions must match. Rescaling a rate multiplies by
the old amount tick divided by the new one, and by the new basis tick
divided by the old one. Sety combines these factors before checking
[scale limits](conversions.md#very-large-scales).

Scaled application, inversion and composition check a zero divisor first.
A zero numerator then gives zero. For other inputs they require the
reduced scale to fit before checking exactness and range.

## Preserve declared partners

Use `sety::ops::checked_compose(outer, inner)` with a typed result to
compose declared integer rates. The inner amount must be exactly the
outer basis. The result keeps the outer amount and the inner basis.
For the broader core operations, use `into_core` explicitly.

With [floating measurements](floats.md), `product`, `quotient` and
`compose` compute at the same float precision. Use `approx_to` separately
when a tick changes.
