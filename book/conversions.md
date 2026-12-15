# Changing units

To convert an integer measurement, first decide whether a partial tick is
valid. A storage allocator needs enough blocks to cover the request. A
decoder that requires complete blocks should reject a partial one.

```rust
use sety::{Error, Rounding, convert::ConvertExt, unit::{Byte, Kibi}};

#[sety::quantity(unit = Byte)]
struct ByteCount(u32);

#[sety::quantity(unit = Kibi<Byte>)]
struct BlockCount(u16);

let bytes = ByteCount::new(2049);
assert_eq!(bytes.try_exact_into::<BlockCount>(), Err(Error::Inexact));

let required: BlockCount = bytes.try_round_into(Rounding::Ceil).unwrap();
assert_eq!(required, BlockCount::new(3));

let reserved: ByteCount = required.total_into();
assert_eq!(reserved, ByteCount::new(3072));
```

Here a block is always one kibibyte. The first two blocks hold 2,048
bytes, leaving one byte for the third. `try_exact_into` rejects that
partial block. `try_round_into` rounds up to reserve enough space.
`total_into` works on the way back because every `u16` number of these
blocks fits exactly in a `u32` byte count.

A conversion requires the same dimension. Positions and spans also keep
their frame. To change the origin, supply an [anchor](positions.md).

## Convert to a named destination

The `sety::convert` functions accept core values, [declared
values](declarations.md) and [typed spans](spans.md). They let you choose
the entire result type, including a different role with compatible storage.
Import `ConvertExt` for the method syntax used above. The free function
`sety::convert::total::<ByteCount>(required)` gives the same result as
`required.total_into()` with a `ByteCount` destination.

| Function | Extension method | Bound on the source for destination `D` |
| --- | --- | --- |
| `try_exact` | `try_exact_into` | `ExactInto<D>` |
| `total` | `total_into` | `WideningInto<D>` |
| `try_round` | `try_round_into` | `RoundInto<D>` |
| `total_round` | `total_round_into` | `RoundInto<D>` |
| `saturating_round` | `saturating_round_into` | `RoundInto<D>` |
| `try_outer` | `try_outer_into` | `SpanGridInto<D>` |
| `try_inner` | `try_inner_into` | `SpanGridInto<D>` |
| `approx` | `approx_into` | `ApproxInto<D>` |

Exact operations cover integer quantities, positions and spans. For integer
rates they change only the scalar. Rounding is for integer quantities and
positions. Use [inner and outer conversion](grids.md) for spans and
[rescaling](composition.md) for rate endpoints. Approximation keeps the
same float precision. Total operations check the [range proof](constants.md)
in addition to the bound.

## Integer quantities and positions

On [core values](core.md) you can choose the unit and scalar separately.
In `try_to::<Byte, u32>()` the first argument selects the destination
unit and the second selects the scalar. You can also let a typed result
supply both.

| Method | Fraction | Range |
| --- | --- | --- |
| `try_to` | `Inexact` | `Overflow` |
| `to` | Every input must convert exactly | Every input must fit |
| `try_round_to` | Round once | Check the rounded answer |
| `total_round_to` | Round once | Every input must fit for every mode |
| `saturating_round_to` | Round once | Clamp the answer |

The last three take a [rounding mode](rounding.md). `to` needs an
integral multiplier and a [portable widening](casts.md). The compiler
also checks the scaled bounds. Converting `u8` kibibytes to `u16` bytes
fails that proof even if the current value is zero. Use `try_to` to
check an individual value.

## Keep the remainder

When the new tick contains a whole number of old ticks, `split` on an
unsigned value returns the whole part and the leftover quantity.
The whole part is a core value. It keeps the scalar and, for a position,
the frame. The leftover bytes below keep their `ByteCount` type.

```rust
use sety::unit::{Byte, Kibi};

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

let bytes = ByteCount::new(2055);
let (blocks, tail) = bytes.split::<Kibi<Byte>>();
assert_eq!(blocks.raw(), 2);
assert_eq!(tail, ByteCount::new(7));
```

Signed `checked_split` uses floor division. The remainder is unsigned.
A value of −1 byte splits into −1 kibibyte and 1,023 bytes. If that
remainder cannot fit the corresponding unsigned width, you get `None`.

## Very large scales

Sety cancels the source and destination [scales](scales.md) first.
For a relative factor `m/d`, exact conversion checks divisibility by `d`
before multiplying by `m`. A fractional answer takes precedence over
overflow, even across both endpoints of a span. Zero converts exactly.

Rounded conversion generally needs both reduced terms to fit `u128`.
A missing term gives `ScaleTooWide` for nonzero inputs. If the multiplier
alone is too large and the denominator is one, a nonzero integer result
already guarantees `Overflow`. Splits, approximate conversions and
infallible rounding need the relative pair to fit at compile time.
