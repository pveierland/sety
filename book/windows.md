# Windows and mutable views

A window borrows a slice and remembers its original coordinates. This is
useful when a buffer holds only part of a file. Byte 4,098 remains byte
4,098 in every nested window that contains it.

```rust
use sety::{Frame, Position, index::WindowMut, unit::{Bit, Byte}};

struct File;
impl Frame for File { type Base = Bit; }
type FileOffset = Position<File, Byte, u64>;

let mut buffer = *b"ABcd";
let mut chunk = WindowMut::try_at(FileOffset::new(4096), &mut buffer).unwrap();
let (header, mut body) = chunk.split_at_mut(FileOffset::new(4098)).unwrap();
assert_eq!(header.as_slice(), b"AB");
body.as_mut_slice().make_ascii_uppercase();
assert_eq!(body[FileOffset::new(4098)], b'C');
assert!(body.get(FileOffset::new(4097)).is_none());
assert_eq!(&buffer, b"ABCD");
```

The core provides `Window::try_at` and `WindowMut::try_at` without an
allocator. The application specifies which position belongs to the first
entry. The start and exclusive end must fit both `usize` and the
unsigned position scalar. An empty window preserves its start.

## Work inside visible bounds

The same methods work on [indexed slices](indexing.md) and
[owned tables](tables.md).

- `start`, `end` and `bounds` expose absolute positions. `len` returns
  a typed count. `is_empty` tests whether the endpoints coincide.
  `first_index` and `last_index` return `None` for an empty view.
- `get` and `as_slice` return ordinary borrowed data. `window(key)`
  keeps the absolute bounds. A nested request must fit entirely inside
  its parent, even when the original buffer is larger.
- `split_at(position)` returns two adjacent windows. Cutting at either
  endpoint is valid. An out-of-bounds cut returns `None`.

Use `indices()` to keep an independent `sety::index::Indices<I>` iterator
over the keys. `iter()` yields elements. `iter_enumerated()` pairs each
element with its absolute position. These iterators support reverse
iteration and know their exact remaining length, even for wide keys.

## Choose the borrow lifetime

Shared `Indexed` and `Window` views are copyable. Their accessors can
return references lasting as long as the backing slice.

With an exclusive view, `get_mut`, `as_mut_slice`, `window_mut` and
`split_at_mut` borrow it temporarily. The split gives two disjoint
writable windows. `iter_mut` and `iter_enumerated_mut` let you update
entries in place. Use `view` for a shared reborrow. You can also iterate
over a shared or mutable reference to a view.

To return a mutable reference from a temporary `IndexedMut` or `WindowMut`,
consume the view. `into_slice` returns the whole visible mutable slice,
`into_mut(key)` selects one entry or subslice, and `into_window(key)`
retains absolute coordinates. The result can then live for the original
storage borrow.
