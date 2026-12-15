# Positions and frames

A position records a coordinate. Its **frame** says where zero is, and its
**delta** is the quantity you can add to move it. A file offset and an offset
into a read buffer can both count bytes while measuring from different origins.

## Move between two origins

Suppose the first byte of a buffer corresponds to byte 1,000 in a file.
To find the byte at file offset 1,012, subtract the buffer's starting
offset. The result belongs to the buffer's coordinate system.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct BufferOffset(u64);

let base = FileOffset::new(1000);
let at = base.checked_add(ByteCount::new(12)).unwrap();
let local = at.into_core().try_relative_to(base.into_core()).unwrap();
let cursor = BufferOffset::from_core(local);
assert_eq!(cursor, BufferOffset::new(12));

let original = cursor.into_core().try_anchored_at(base.into_core()).unwrap();
assert_eq!(FileOffset::from_core(original), at);
```

Both positions move by `ByteCount`. Each `frame = Self` gives its
position a distinct origin. The two positions cannot be subtracted
directly. See [a frame mismatch](diagnostics.md#same-unit-different-coordinate-systems).

Changing frames is an explicit [core operation](core.md).
`try_relative_to` subtracts the anchor and `try_anchored_at` adds it
back. `from_core` names the result. Both operations keep the tick and
scalar. An unsigned position before the anchor gives `Error::Overflow`.
The same operations can move both ends of a [core span](spans.md).
Floating positions use `relative_to` and `anchored_at`.

To share one frame between several position types, declare
`#[sety::frame(of = Byte)] struct File;` and use `frame = File`.
Keep track of which actual file each position belongs to.

## Choose a distance

`ORIGIN` is coordinate zero. `is_origin` tests it. `offset` returns the
delta from zero and `from_offset` restores the position. For another origin,
choose the result you need.

| Expression on integers | Meaning |
| --- | --- |
| `end.checked_offset_from(start)` | End minus start in the usual delta type |
| `end.checked_signed_offset_from(start)` | Same calculation in the signed type of that width |
| `end.checked_distance_from(start)` | Unsigned length, or `None` if end comes first |
| `end.saturating_distance_from(start)` | Unsigned length, with zero for a reversed pair |
| `end.saturating_offset_from(start)` | Difference clamped to the usual delta's bounds |
| `end.abs_diff(start)` | Unsigned separation in either direction |

An unsigned length can cover the whole distance from signed `MIN` to `MAX`.
To form an interval, use [`checked_range`](ranges.md) or an [ordered span](spans.md).

## One-based numbers

Use `try_from_ordinal(1)` to read the first item as `ORIGIN`. `try_ordinal()`
adds one to a nonnegative coordinate. A nonpositive input ordinal or a
negative output coordinate gives `InvalidOrdinal`. Encoding `MAX` gives
`Overflow`. For array offsets, keep the zero-based value and see
[typed indexing](indexing.md).
