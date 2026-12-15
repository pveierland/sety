# Ordered spans

A span keeps two integer positions in order. It represents a half-open
interval, written `[start, end)`. Equal endpoints describe an empty cursor
at a particular place. A cursor at byte 12 differs from one at byte 14.

A `FileRegion` can describe both the header and the
body of a file. The two regions below touch at byte 12. Only the body
includes that byte.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

#[sety::span]
struct FileRegion(sety::Span<FileOffset>);

let header = FileRegion::try_new(FileOffset::new(4)..FileOffset::new(12)).unwrap();
let body = FileRegion::try_new(FileOffset::new(12)..FileOffset::new(20)).unwrap();
assert_eq!(header.len(), ByteCount::new(8));
assert!(!header.contains(body.start()));
assert!(!header.overlaps(body));
let boundary = FileRegion::empty_at(body.start());
assert_eq!(header.intersection(body), Some(boundary));
assert_eq!(header.merge(body).unwrap().raw_range(), 4..20);
```

## Choose a representation

`FileRegion` gives the interval a name you own. Its field,
`Span<FileOffset>`, keeps the exact position type and its `ByteCount`
delta. Use `region.span()` when another function expects this field.

You can also use `Span<P>` directly with any integer position `P`.
`CoreSpanOf<P>` names its underlying [core representation](core.md),
`CoreSpan<F, U, T>`, with frame, unit and scalar specified separately.
Use `into_core` and `from_core` to move between these forms.

Both library forms are available without features. Only `CoreSpan`
implements `RangeBounds`. Use `position_range()` to pass owned endpoints
to a Rust range API.

## Construct and inspect

`try_new(start..end)` rejects reversed endpoints. `try_from_start_len`
takes an unsigned extent and checks the exclusive end for overflow.
`empty_at(p)` keeps `p` as both endpoints.

`start` and `end` are always available. `first` and `last` return `None`
when `is_empty` is true. Otherwise `last` is one step before `end`.
`len` is the unsigned distance. Ordering compares start first, then end.

## Compare intervals

| Method | Result |
| --- | --- |
| `contains(p)` | Includes start and excludes end |
| `contains_span(child)` | Both child bounds lie within the parent's closed bounds |
| `overlaps(other)` | The two share at least one included position |
| `intersection(other)` | The shared interval, an empty cursor if bounds touch, or `None` across a gap |
| `hull(other)` | Smallest span covering both, including any gap |
| `merge(other)` | Hull if the spans touch or overlap, otherwise `None` |
| `difference(other)` | The nonempty pieces left after removal |

`Difference` has variants `Empty`, `One(piece)` and `Two(left, right)`.
Iterating it yields the pieces in increasing order.

## Move the interval

`checked_add` and `checked_sub` translate both endpoints by a delta.
The `_signed` and `_unsigned` variants accept the corresponding signed
displacement or unsigned extent. If either endpoint overflows, the whole
move returns `None`.

To compare different declared regions over the same position type,
use each region's `span()` first. `relative_range` already accepts a
child with the same position type, even when the region names differ.
`position_range`, `raw_range` and `try_to_usize_range` give absolute
bounds. Only `relative_range` subtracts the parent's start.

See [splitting and traversal](traversal.md), [alignment](grids.md) and
[range conversion](ranges.md) for the operations that change how you
consume an interval.
