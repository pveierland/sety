# Type sets and membership

Name a set of representations when several declarations follow one
external rule. For example, a protocol may allow the same two widths
for byte counts and sequence numbers. The two kinds of number should
still be different Rust types.

```rust
use sety::{ReprFor, unit::Byte};

mod protocol {
    sety::type_set!(pub WireWidths = [u32, u64]);
}

#[sety::quantity(unit = Byte, repr = protocol::WireWidths)]
struct PayloadBytes<T>(T);

#[sety::unit]
struct Packet;

#[sety::quantity(unit = Packet, repr = protocol::WireWidths)]
struct PacketCount<T = u32>(T);

fn payload<T: ReprFor<PayloadBytes<T>>>(raw: T) -> PayloadBytes<T> {
    PayloadBytes::new(raw)
}

assert_eq!(payload(1024_u64).raw(), 1024);
let packets: PacketCount = PacketCount::new(3);
assert_eq!(packets.raw(), 3);
```

Built-in groups are shortcuts.
Your own sets work across modules and crates.

## What a set means

A set contains one or more of the fourteen scalar primitives. Write
unqualified names once each inside brackets. No aliases, paths or nested
sets belong in that list. `usize` and `isize` stay distinct from every
fixed width. Two sets with the same members in different orders are the
same Rust type.

Any nonempty subset is a valid set. A particular [numeric family](families.md)
also needs a coherent set of operations. For instance, `[u32, f64]` works
for a membership check but cannot define one numeric family.

`type_set!` and family declarations reserve their names in Rust's type
and macro namespaces. Use `pub use` to export both. A type alias works
for bounds but cannot supply the metadata for `repr` or inheritance.

## Express a generic bound

| Bound | Use it when |
| --- | --- |
| `T: ReprFor<protocol::WireWidths>` | A generic API follows the protocol directly |
| `T: ReprFor<PayloadBytes<T>>` | You know the family and want a form that works without a default |
| `T: ReprFor<PacketCount>` | The family has a default member |
| `T: ReprFor<PacketCount<u32>>` | You want to refer to the selection through one admitted member |

Use `ReprFor` with a known set or a numeric family. It implies `Scalar`.
A fixed wrapper, core value or string owner cannot select a set. A
generic span member also needs `Int` for its endpoints.

All members of a family describe the same selection. The last bound
can admit `u64` too. Membership in a narrower set also permits use in
a wider set that contains it.

Add a [scalar capability](generic.md#scalar-bounds) when you need a
particular calculation. For example, `T: ReprFor<PayloadBytes<T>> + Int`
permits shared integer operations. For a cast, also require the destination
to be a member and prove `WidensTo` for an infallible change.
