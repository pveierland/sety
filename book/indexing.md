# Typed slice indices

An index into a list of documents has a different meaning from an index
into a list of users. Give each list a position type. A typed view then
checks the position type at compile time and the bounds at runtime.

## Bind a slice to its model

`Element<Document>` means one document. `DocIndex` identifies a position
in the list. `DocumentCount` measures how many entries separate two positions.

```rust
use sety::{Element, index::SliceExt};

struct Document { title: &'static str }

#[sety::quantity(unit = Element<Document>)]
struct DocumentCount(usize);

#[sety::position(frame = Self, delta = DocumentCount)]
struct DocIndex(usize);

let rows = [Document { title: "Intro" }, Document { title: "Appendix" }];
let docs = rows.indexed::<DocIndex>();
assert_eq!(docs[DocIndex::new(1)].title, "Appendix");
assert!(docs.get(docs.end()).is_none());
assert_eq!(docs.get(..DocIndex::new(1)).unwrap().len(), 1);
```

Import `sety::index::SliceExt`. `indexed` gives an `Indexed` view.
`indexed_mut` gives an exclusive `IndexedMut` view. Both require the unit
to identify the slice element type and every `usize` to fit the index.
Use a [named element unit](units.md#associate-a-unit-with-a-stored-item)
if you need your own vocabulary.

For another unsigned width, use `try_indexed` or `try_indexed_mut`.
The exclusive end must fit. A `u8` view can cover 255 entries starting
at zero. A slice of 256 entries would need to store end 256.

## Associate a parallel column

Suppose a separate slice stores one score per document. Use
`Indexed::<DocIndex, _>::associate(scores)` to give that slice document
coordinates. `IndexedMut::associate` does the same for a mutable slice.
The `try_associate` variants check the actual end.

This operation is an explicit promise by your application that the two
orders agree. Check lengths and keep the sequences in sync. Sety checks
each access against its own slice.

## Select an entry or interval

`get` and `get_mut` return `None` for invalid input. Brackets panic.
Use the exact position type. A count, raw `usize` or position from another
frame cannot select an entry.

| Key | Selects |
| --- | --- |
| `i` | One element |
| `a..b` | From a up to b |
| `..b`, `a..`, `..` | Prefix, suffix or entire visible view |
| A [span](spans.md) over this position | Its ordered interval |

The finite and open-ended range forms also support the copyable
`core::range` versions. Inclusive ranges are unsupported. A slice returned
by `get` has local indices. A [window](windows.md) preserves the original
coordinates.

## Direct brackets

Use `index(element = E)` on a declared unsigned
position or span to support direct indexing and mutation of `[E]`.

```rust
use sety::Element;

struct Row { selected: bool }

#[sety::quantity(unit = Element<Row>)]
struct RowCount(usize);

#[sety::position(frame = Self, delta = RowCount, index(element = Row))]
struct RowIndex(usize);

#[sety::span(index(element = Row))]
struct Selection(sety::Span<RowIndex>);

let mut rows = [Row { selected: false }, Row { selected: false }];
let selection = Selection::try_new(RowIndex::new(0)..RowIndex::new(1)).unwrap();
for row in &mut rows[selection] {
    row.selected = true;
}
assert!(rows[RowIndex::ORIGIN].selected);
```

Direct brackets check only the requested access. Arrays inherit slice
indexing. For a vector use `as_slice` or `as_mut_slice`. A raw slice's
`get` still expects a standard slice index. Use a typed view for typed
`get`, ranges or enforcement of one particular frame.

## Custom selectors

An application can implement `sety::index::SliceKey<I>` for its own
selector. Choose `Raw = usize` for an entry or `Raw = core::ops::Range<usize>`
for a slice. `resolve(self, domain)` receives the absolute bounds as a
host range. Check order and containment before subtracting the domain's
start. Return `None` on failure. Sety still checks the resulting local
index against the visible slice.

A handwritten span can use `position_range()` on its typed representation
or supply this selector itself. A `CoreSpan` selects by its core position
type, even if you obtained it from a declared span.
