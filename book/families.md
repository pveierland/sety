# Representation families

A file format may use 32-bit offsets in its original version and 64-bit
offsets in its successor. One **family** can describe
the same role at both widths.

```rust
use sety::unit::Byte;

#[sety::frame(of = Byte)]
struct File;

#[sety::quantity(unit = Byte, repr = [u32, u64])]
struct ByteCount<T = u64>(T);

#[sety::position(frame = File, delta = ByteCount<T>, repr = inherit)]
struct FileOffset<T>(T);

#[sety::span(repr = inherit)]
struct FileRegion<T>(sety::Span<FileOffset<T>>);

let start = FileOffset::new(4096_u32);
let old = FileRegion::try_from_start_len(start, ByteCount::new(512_u32)).unwrap();
let current: FileRegion<u64> = old.cast();
let bytes: ByteCount = current.len();
assert_eq!(bytes.raw(), 512_u64);
```

Changing the region's width also changes both endpoint and count types.
A default such as `T = u64` applies when the argument is omitted in a
type. In an expression, use a suffix, an explicit type argument or the
expected result to guide inference. An unconstrained `42` can fall back
to `i32`.

## Select the members

Declare one type parameter without inline bounds or a `where` clause.
Use the parameter as the scalar field, or in the span's position type.
Use an explicit unit and frame shared by all members.
`unit = Self` and `frame = Self` are reserved for fixed declarations.

| `repr` choice | Members |
| --- | --- |
| `unsigned_int` | All unsigned integer primitives |
| `signed_int` | All signed integer primitives |
| `int` | Both signs at every integer width |
| `float` | `f32` and `f64` |
| `[u16, u32]` | Exactly the listed representations |
| `protocol::Widths` | Your own [type set](sets.md) |
| `inherit` | The selection of a linked family |

Use a nonempty selection. If it mixes integer signs, include both
signs of every chosen width, for example `[u32, i32, u64, i64]`.
Keep floats in their own family. Spans require integers.
A default must be a selected member.

## Inherit a selection

A position inherits from `delta`, a span from its point, and a rate
from `amount`. Inheritance copies only the members. Choose the default,
visibility, operators and other settings on each declaration.

Write the immediate source as `ByteCount<T>` or a path to that family.
A `use` rename or re-export works. A Rust type alias, a fixed argument,
a core type or a handwritten type cannot provide the selection. Choose
an explicit set for those cases. Every chain must reach an explicit
selection.

All links must support every selected member. A rate checks its basis
independently. It may use a fixed `RecordCount(u32)` with either integer
amount width. A floating basis must use the same scalar as the amount.
Use an explicit narrower set if another link supports fewer widths.

## Name signed and unsigned partners

An **extent** is an unsigned distance. A **signed delta** can describe
motion in either direction. A quantity is its own same-sign partner.
By default the other sign uses the corresponding core quantity. A
mixed-sign family supplies both itself.

When both roles have their own names, link them in both directions.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte, repr = [u32, u64], signed_delta = Adjustment<T::Signed>)]
struct ByteCount<T>(T);

#[sety::quantity(unit = Byte, repr = inherit, extent = ByteCount<T::Unsigned>)]
struct Adjustment<T>(T);

let used = ByteCount::new(100_u32);
let released = Adjustment::new(-12_i32);
assert_eq!(used.checked_add_signed(released), Some(ByteCount::new(88)));
assert_eq!(released.unsigned_abs(), ByteCount::new(12));
```

Both partners must cover exactly the same widths and unit. One side
can inherit by switching signs. The other must choose its selection.
Fixed integer types can link directly with `signed_delta = Adjustment`
and `extent = ByteCount`. A position and its spans get these partners
from the position's delta.

## Choose conversion traits

Integer families provide `cast` and `try_cast` for admitted widths.
`conversion_traits = all` also generates the standard `From` and
`TryFrom` pairs by default. Choose `conversion_traits = none` to
reduce generated implementations while keeping the [cast methods](casts.md).
This setting belongs to each family independently.

Float families with both widths support `From` for `f32` to `f64`.
Use the [floating-point methods](floats.md) to narrow. Arithmetic between
members still requires the same width unless a method explicitly allows
a different one.
