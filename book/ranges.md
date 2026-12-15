# Rust ranges

Use `start..end` when an API expects an ordinary Rust range. The start
is included and the end is excluded. A range can be backwards, so check
its order before interpreting it as a length.

Import `sety::RangeExt` for the range methods. Here `FileOffset`
and `ByteCount` distinguish locations from distances.

```rust
use sety::{RangeExt, unit::Byte};

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

let start = FileOffset::new(80);
let record = start.checked_range(ByteCount::new(12)).unwrap();
assert_eq!(record.checked_len(), Some(ByteCount::new(12)));
let field = FileOffset::new(82)..FileOffset::new(86);
assert_eq!(record.relative_range(field), Some(2..6));
assert_eq!(record.try_span().unwrap().end(), FileOffset::new(92));

let backwards = FileOffset::new(5)..FileOffset::new(2);
assert_eq!(backwards.checked_len(), None);
```

`checked_range` takes an unsigned length. It returns `None` if the exclusive
end would overflow. An empty range at the maximum coordinate is valid.

## Keep the right origin

`raw_range()` copies the stored numbers in input order, even for a
reversed pair. `try_to_usize_range()` checks order first and then checks
that both absolute coordinates fit the host.

`parent.relative_range(child)` checks containment and returns offsets
from the parent start. Only those offsets need to fit `usize`. This works
even if the absolute coordinates are negative or larger than a host index.
An empty child at either boundary is valid.

## Require order once

`try_span()` returns an [ordered span](spans.md). `try_positions()` checks
the same bounds and returns an [iterator](traversal.md) over the included
positions. Both report `Error::Reversed` for a backwards range.

These methods borrow either `core::ops::Range` (the `..` syntax) or
`core::range::Range` (the copyable form). Convert either form into a span
with `TryFrom`. Convert a span back with `From` or `position_range()`.
For open-ended selectors on actual storage, see [slice keys](indexing.md).
