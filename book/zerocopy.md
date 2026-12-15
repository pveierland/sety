# zerocopy

<!-- test-features: zerocopy-0_8 -->

Enable `zerocopy-0_8` for zerocopy 0.8 trait implementations on sety's
core types. The [available traits](#available-traits) depend on the value.
For example, a byte count can be read from arbitrary bytes of the right
size. A span also needs an endpoint order check.

Add zerocopy directly so you can import its traits. The `derive` feature
also lets you derive those traits for your own records.

```sh
cargo add sety --features zerocopy-0_8
cargo add zerocopy@0.8 --features derive
```

## Read and write a native field

```rust
use sety::{Quantity, unit::Byte};
use zerocopy::{FromBytes, IntoBytes};

type PayloadBytes = Quantity<Byte, u32>;
let field = 4096_u32.to_ne_bytes();
let size = PayloadBytes::read_from_bytes(&field).unwrap();
assert_eq!(size.raw(), 4096);
assert_eq!(size.as_bytes(), &field);
```

This reads a native-endian value. The bytes contain no unit or width
information. For a fixed little-endian file field use `u32::from_le_bytes`
before `PayloadBytes::new`, or an explicit byte-order field in the record.
See [layout](layout.md) for the scalar representation guarantees.

## Available traits

Core quantities, positions and rates support `KnownLayout`, `Immutable`,
`IntoBytes` and `FromBytes`. The latter includes its input supertraits.
`Unaligned` is available for `u8` and `i8`. Atomic cells have no byte
access.

`CoreSpan` and `Span<P>` expose an ordered pair of native positions.
They support `KnownLayout`, `Immutable` and `IntoBytes`, with the same
one-byte condition for `Unaligned`. Reading arbitrary bytes could put
the end before the start. These spans therefore omit `FromZeros`,
`TryFromBytes` and `FromBytes`. Decode the two coordinates separately
and call [`try_new`](spans.md#construct-and-inspect).

## Local records

A [declared scalar](declarations.md) can derive the zerocopy traits
directly after its sety attribute. Use the application's derive dependency.
Sety's feature is needed when relying on its implementations for core
fields. For a declared span derive only the output and layout traits
supported by its field.

Choose a concrete width, review alignment and padding for the enclosing
record and validate all semantic restrictions after reading. A byte
view by itself gives no proof that a record belongs to a particular
format version, unit or frame.
