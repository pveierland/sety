# Understanding a type error

A type error in sety often points to a choice the application needs to
make. Start with the two values in the call. Check their roles and
origins before changing a width or looking at a long unit expression.

## Same unit, different coordinate systems

The following example deliberately fails to compile. Both offsets count
bytes. The start of a buffer can be anywhere in the file.

```compile_fail,E0308
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct BufferOffset(u64);

let start = FileOffset::new(4096);
let cursor = BufferOffset::new(8);
let _ = start.checked_distance_from(cursor);
```

Rust expects a `FileOffset` and finds a `BufferOffset`. If the buffer
begins at file offset 4,096, use `start` as its anchor. The expression
`cursor.into_core().try_anchored_at(start.into_core())` gives the file
coordinate 4,104. Wrap the result with `FileOffset::from_core`.
See [positions and frames](positions.md) for a complete example.

## Same storage, different roles

A packet limit and a request size can both be byte counts. A function
that takes one declared role rejects the other. Keep that check in
place unless the operation really changes the role.

For example, a decoder can promote a header field into a buffer capacity
after checking that the value meets its allocation policy.

```rust
use sety::{convert::ConvertExt, unit::Byte};

#[sety::quantity(unit = Byte)]
struct PayloadBytes(u32);

#[sety::quantity(unit = Byte)]
struct BufferCapacity(u64);

fn capacity(requested: PayloadBytes) -> Option<BufferCapacity> {
    if requested > PayloadBytes::new(1_048_576) {
        return None;
    }
    Some(requested.total_into())
}

assert_eq!(capacity(PayloadBytes::new(512)).unwrap().raw(), 512);
assert_eq!(capacity(PayloadBytes::MAX), None);
```

`total_into` explicitly chooses the compatible destination type.
`cast` would keep a [family](families.md) and change its scalar.

## Other common messages

| Symptom | What to check |
| --- | --- |
| Cannot subtract two unsigned counts | Decide how to handle a [shortfall](quantities.md#counts-and-differences) |
| `i32` fails a representation bound | Add a suffix such as `42_u32` or an expected [family member](families.md) |
| A conversion fails during constant evaluation | Check whether **every** source value fits. Use [`try_to`](conversions.md) to check one value |
| `KnownFactor` or `Raise` is missing | Check the [short form tables](scales.md#choose-a-factor-or-power) or use a literal macro |
| Independent units share an ordering slot | Share the original type or give one a distinct [namespace](units.md#share-a-vocabulary) |
| A named set is unavailable to a declaration | Export the set with `pub use` so both [namespaces](sets.md#what-a-set-means) are available |
| A declaration macro cannot be found | Check the [library path](declarations.md#library-paths-and-visibility) and any Cargo rename |
| An integration or owned type is unavailable | Check the [optional features](setup.md#select-features) |

If the compiler accepts the types and a call returns an error, see
[handling errors](errors.md).
