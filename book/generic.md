# Generic code and custom types

Choose a bound for the operation a function needs. For example, a helper
that accounts for two equal buffer segments only needs checked addition.
It can work with a core position, a declared position or a type you own.

```rust
use sety::{Quantity, ops::CheckedAdd, unit::Byte};

fn add_two_segments<P, D: Copy>(start: P, step: D) -> Option<P>
where
    P: CheckedAdd<D, Output = P>,
{
    start.checked_add(step)?.checked_add(step)
}

type ByteCount = Quantity<Byte, u32>;
let used = ByteCount::new(128);
let after = add_two_segments(used, ByteCount::new(64)).unwrap();
assert_eq!(after, ByteCount::new(256));
```

The open traits `ops::CheckedAdd`, `CheckedSub` and `CheckedMul` take
a right operand and name an associated `Output`. They require no operator
overload. Integer quantities, positions and spans can add and subtract
their displacements. Quantities multiply by a scalar. Integer rates
multiply by their basis quantity to produce an amount.

## Give an existing type a core representation

A handwritten implementation of the `value` traits can reuse conversions
without changing the public type or storing extra state.

```rust
use sety::{Quantity, convert, unit::{Byte, Kibi}, value::Value};

#[derive(Clone, Copy)]
struct CacheBytes(u32);

impl Value for CacheBytes {
    type Core = Quantity<Byte, u32>;

    fn into_core(self) -> Self::Core { Quantity::new(self.0) }
    fn from_core(value: Self::Core) -> Self { Self(value.raw()) }
}

let size = CacheBytes(4096);
let blocks: Quantity<Kibi<Byte>, u32> = convert::try_exact(size).unwrap();
assert_eq!(blocks.raw(), 4);
```

Both directions must be total and preserve the value through a round trip.
For a core value, both methods return the input unchanged. Preserve
floating bits, including signed zeros and NaNs. A type that forbids zero cannot accept every such core value.
Keep a checked constructor for that restriction instead.

## Value traits

All the traits below live under `sety::value`. Their names describe
capabilities. The types at the crate root, such as `sety::Quantity`,
store actual values.

| Bound | Information available |
| --- | --- |
| `Value` | `Core`, `into_core` and `from_core` for a `Copy` value |
| `ScalarValue` | `Scalar`, `new` and `raw`, supplied automatically for scalar-backed cores |
| `Affine` | A quantity or position with a `Unit` and a matching `Delta` |
| `Quantity` | Its own delta, with `ZERO` and `ONE` |
| `Position` | A `Frame` and `ORIGIN` |
| `IntQuantity` | Integer bounds, unsigned `Extent` and signed `SignedDelta` |
| `IntPosition` | Integer bounds and an integer delta |
| `UnsignedPosition` | Unsigned coordinates whose delta is its own extent |
| `Span` | Exact endpoint `Position` |
| `Rate` | `Amount` and `Basis` quantities, `ZERO` and `ONE` |
| `IntRate` | Integer bounds and two integer quantity partners |
| `FloatRate` | Both partners use the same float as the rate |

`ExtentOf<P>` and `SignedDeltaOf<P>` select the companions of a position's
delta. `UnsignedPosition` and `FloatRate` follow automatically from
the matching relationships. Implement `Affine` explicitly when supplying
a displacement type by hand. Keep all constants and partner types in
agreement with your core. For a link used by a macro in const code,
also supply matching inherent const bridges and accessors.

[Text and byte strings](strings.md) have their own `Text` and `ByteString`
traits. Their identity follows the view and its domain.

## Scalar bounds

`Scalar` covers the twelve primitive integers and `f32` and `f64`.
It supplies `ZERO`, `ONE` and `Magnitude`, the unsigned partner or the
float itself. `SignedScalar` covers signed integers and both floats.
`Float` is specific to the two floats.

`Int` adds `Signed`, `Unsigned`, `BITS`, `MIN` and `MAX`. Use `SignedInt`
or `UnsignedInt` for one sign. Use `WidensTo` for a [portable widening](casts.md)
and `ReprFor` for a [family's members](sets.md).

The primitive implementations are closed. You can introduce your own
units, prefixes, frames, roles, selections and value types without
extending that primitive list.
