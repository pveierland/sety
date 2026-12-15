# Walking and splitting spans

To process a region in fixed-size requests, partition it from its start.
A final short request covers the tail. The iterators need no allocation.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

#[sety::span]
struct FileRegion(sety::Span<FileOffset>);

let start = FileOffset::new(10);
let region = FileRegion::try_from_start_len(start, ByteCount::new(11)).unwrap();
let mut chunks = region.checked_chunks(ByteCount::new(4)).unwrap();
assert_eq!(chunks.next_back().unwrap().raw_range(), 18..21);
assert_eq!(chunks.next().unwrap().raw_range(), 10..14);
assert_eq!(chunks.next().unwrap().raw_range(), 14..18);
assert_eq!(chunks.next(), None);
```

`checked_chunks` rejects a zero step. The step is an unsigned quantity.
An empty span has no chunks. Reverse traversal visits the same boundaries
in reverse order, which is why the short piece comes first above.

## Split once

`split_at(p)` returns the two spans on either side of position `p`.
`split_at_offset(n)` takes an unsigned distance from the start instead.
A split at either boundary produces an empty piece. A split outside the
bounds returns `None`.

## Visit positions

`for p in region` and `region.iter()` both visit each included position.
The iterator is `sety::span::Iter<P>`. Chunking yields
`sety::span::Chunks<H>` where `H` is the original span type.

Both iterators are double-ended and fused. Once exhausted, they stay
exhausted. Clone one to keep an independent cursor. `nth`, `nth_back`,
`last` and `count` use the remaining bounds directly.

A span can be longer than `usize::MAX`. In that case `size_hint()` returns
`(usize::MAX, None)` and `count()` panics. Use the span's typed `len()`
when you need the whole distance. The iterators implement
`ExactSizeIterator` for `u8`, `i8`, `u16`, `i16`, `usize` and `isize`
coordinates, whose unsigned distances always fit a host index.

See [ordered spans](spans.md) for construction and [windows](windows.md)
for slicing actual storage at a position.
