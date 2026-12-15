# Layout and performance

You can introduce a semantic type one field at a time. Keep parsing and
output at the edges of the program. Inside, pass the typed value to functions
that need to know what the number means.

Replacing a `u32` payload size in this
C-compatible header leaves the field at byte offset four.

```rust
use core::mem::{align_of, offset_of, size_of};

#[sety::quantity(unit = sety::unit::Byte)]
struct PayloadBytes(u32);

#[repr(C)]
struct Header {
    tag: u32,
    len: PayloadBytes,
}

assert_eq!(size_of::<PayloadBytes>(), size_of::<u32>());
assert_eq!(align_of::<PayloadBytes>(), align_of::<u32>());
assert_eq!(offset_of!(Header, len), 4);
let header = Header { tag: 1, len: PayloadBytes::new(80) };
assert_eq!(header.len.raw().to_le_bytes(), 80_u32.to_le_bytes());
```

## What occupies space?

- A quantity, position or rate is transparent over its scalar. Declaring
  a new role adds no tag, pointer or unit field. This holds for compound
  units too.
- An ordered span stores two positions in start, end order. A typed span
  and a declared span add no storage to those endpoints.
- A [string](strings.md) wraps its view or chosen storage. A borrowed view
  retains the length of the underlying slice.
- An [`Atomic<V>`](atomic.md) wraps a native atomic word, whose alignment can be
  stricter than the scalar's.

Check the enclosing record's own layout rules. Rust can reorder fields of
an ordinary Rust struct. Use an explicit representation where layout is a
contract. Specify byte order and validation separately for [native
bytes](zerocopy.md) and [wire data](serde.md).

## What costs time?

A name or unit introduces no runtime lookup or dynamic dispatch. The
scalar wrappers can compile down to the same instructions as the underlying
arithmetic. For example, on x86-64 Linux with Rust 1.96, checked addition
compiled to five instructions with no calls for a `u64`, a core quantity and
a declared byte count at optimization levels `3` and `s`. The unoptimized
builds differed. Counts can vary with the compiler, options and target.

Changing units can require multiplication, division, rounding or a range
check. Validating a string examines its contents. An atomic update can retry.
These costs depend on the work you request. If a path is critical, benchmark
it with your real inputs and target.

For large [families](families.md), selecting only the widths you need also
reduces the number of implementations Rust has to compile.
