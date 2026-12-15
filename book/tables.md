# Owned index tables

<!-- test-features: alloc -->

Enable `alloc` to keep a vector and its position type together.
`IndexTable<I, T>` owns entries of type `T` indexed by an unsigned
position `I`. The table's size stays fixed so its exclusive end keeps
fitting the chosen scalar.

```sh
cargo add sety --features alloc
```

```rust
use sety::{Element, Frame, Position, index::IndexTable};

struct Document;
struct Catalog;
impl Frame for Catalog { type Base = Element<Document>; }
type DocIndex = Position<Catalog, Element<Document>, u16>;

let mut scores = IndexTable::<DocIndex, _>::try_from_vec(vec![0_u32; 3]).unwrap();
let hit = DocIndex::new(1);
scores[hit] += 5;
assert_eq!(scores.get(hit), Some(&5));
let top = scores.iter_enumerated().max_by_key(|(_, score)| **score).unwrap();
assert_eq!(top.0, hit);
```

This table stores scores in document order. As with an
[associated slice](indexing.md#associate-a-parallel-column), the
application owns the relationship between entries and keys.

## Build or recover

`from_vec` is available when any `usize` length fits the key.
`try_from_vec` checks the actual length and returns a `TableError<T>`
on failure. Its `error()` gives the cause and `into_vec()` recovers the
original vector. Converting the failure to `sety::Error` with `?` gives
up the vector.

```rust
use sety::{Element, Error, Frame, Position, index::IndexTable};

struct Channel;
struct Mixer;
impl Frame for Mixer { type Base = Element<Channel>; }
type ChannelIndex = Position<Mixer, Element<Channel>, u8>;

let levels = vec![0_u16; 256];
let failure = IndexTable::<ChannelIndex, _>::try_from_vec(levels).unwrap_err();
assert_eq!(failure.error(), Error::Overflow);
assert_eq!(failure.into_vec().len(), 256);
```

Index 255 fits, but a table of 256 entries needs 256 as its exclusive end.

## Borrow or resize

`view` and `view_mut` borrow the table as typed slices. The table also
supports direct checked access, brackets, [windows, splitting and
iteration](windows.md) using the same rules. `as_slice` and `as_mut_slice`
expose ordinary slices. To change the size, recover the vector with
`into_vec`, modify it and bind it again.

`Default` creates an empty table. Cloning, equality and hashing follow
the entries when their traits allow it.
