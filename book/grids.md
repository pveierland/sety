# Alignment and span conversion

A grid is a set of evenly spaced positions measured from zero. To read a
byte range from a device that transfers full sectors, round the request
outward. To find sectors completely covered by the request, round inward.

```rust
use sety::{CoreSpan, Frame, Position, Quantity, unit::{Bit, Byte}};

#[sety::unit(of = Byte, factor(512))]
struct Sector;
struct Disk;
impl Frame for Disk { type Base = Bit; }
type DiskOffset = Position<Disk, Byte, u64>;

let request = CoreSpan::try_new(DiskOffset::new(100)..DiskOffset::new(1100)).unwrap();
let read = request.try_outer_to::<Sector, u64>().unwrap();
let full = request.try_inner_to::<Sector, u64>().unwrap();
assert_eq!(read.raw_range(), 0..3);
assert_eq!(full.raw_range(), 1..2);

let aligned = request.checked_align_outer(Quantity::new(512)).unwrap();
assert_eq!(aligned.raw_range(), 0..1536);
assert_eq!(aligned.relative_range(request), Some(100..1100));
```

`read` counts sectors. `aligned` describes the same read in bytes. The
last line gives the slice to return from a buffer filled by that read.
No optional features are required.

## Align in the current unit

`is_multiple_of` tests a quantity. `is_aligned` tests a position.
Both allow negative steps. At step zero only zero or the origin passes.

To move a quantity or position to a grid point, use
`checked_align(step, mode)`. It [rounds](rounding.md) the step number
and multiplies back. `checked_align_outer` and `checked_align_inner` move
both span endpoints. These operations require a positive step. A bad
step, an impossible interval or an out-of-range result returns `None`.

## Express a span in another unit

`CoreSpan::try_to` requires **both endpoints** to convert exactly.
`to` requires a [total conversion](conversions.md). For a typed or
declared span, use `convert::try_exact` or `convert::total` with the
target span type.

- `try_outer_to` rounds the start down and the end up. An empty cursor
  stays empty at the rounded-down position.
- `try_inner_to` rounds the start up and the end down. Equal results
  form a valid cursor. If the two cross, the result is `NoGridPoint`.

For named destinations use `convert::try_outer` and `convert::try_inner`.
The grid check precedes the range check. An endpoint that falls outside
the destination scalar gives `Overflow`. An unavailable relative scale
gives `ScaleTooWide` unless both endpoints are zero.

For example, a cursor at byte 3 on a four-byte grid rounds outward to
a cursor at zero. Inward conversion fails. Keep the original position
or a [split remainder](conversions.md#keep-the-remainder) if you need
its exact location.
