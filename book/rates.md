# Rates

A rate tells you how much you get for one item. A filesystem reports
its block size in bytes per block. Use that number to work out how many
bytes you can store, or how many blocks to reserve.

Name the two quantities and the rate that
connects them. The **amount** is a `ByteCount`. The **basis** is a
`BlockCount`. Each has its own representation.

```rust
use sety::{Rounding, unit::Byte};

#[sety::quantity(unit = Byte)]
struct ByteCount(u32);

#[sety::quantity(unit = Self)]
struct BlockCount(u16);

#[sety::rate(amount = ByteCount, per = BlockCount)]
struct BlockSize(u32);

let size = BlockSize::new(4096);
let capacity = size.checked_apply(BlockCount::new(3)).unwrap();
assert_eq!(capacity, ByteCount::new(12_288));

let data = ByteCount::new(9000);
let (full, tail) = size.checked_inverse_split(data).unwrap();
assert_eq!(full, BlockCount::new(2));
assert_eq!(tail, ByteCount::new(808));

let needed = size.checked_inverse(data, Rounding::Ceil).unwrap();
assert_eq!(needed, BlockCount::new(3));
```

Here the block size can vary between filesystems. If a format always
uses the same number of bytes per block, you can encode that choice in
a [unit](units.md) and use a [conversion](conversions.md).

## Apply or invert

`checked_apply` multiplies by a basis quantity. The amount uses the rate's
scalar, even when the input count uses a different width. If the answer
overflows, `checked_apply` returns `None`. `saturating_apply` clamps it.

`checked_inverse` divides an amount by the rate. Choose a [rounding
mode](rounding.md). The declaration fixes the result type to `BlockCount`.
`checked_inverse_split` uses floor division and retains the remainder in
amount units. For signed inputs a nonzero remainder has the rate's sign.
A zero rate or an answer outside the chosen representation gives `None`.

For an answer in a different basis tick, call `into_core()` and use
`try_inverse_to` or `try_round_inverse_to`. They change the tick as part
of the division.
See [combining rates](composition.md) for calculations with more than one
scale and [floats](floats.md) for continuous rates.

## The two sides of a rate

`amount_per_one` extracts a quantity for one basis tick.
`from_amount_per_one` restores the rate when the basis is known.
`ZERO`, `ONE`, `is_zero`, integer `MIN` and `MAX` describe its scalar.
Signed integer rates also support `is_negative`, `checked_neg` and `checked_abs`.

The [core type](core.md) `Rate<Amount, Basis, T>` records both units and
the scalar `T`. On a declared rate, `rate.into_core().into_quantity()`
yields a quantity in `Per<Amount, Basis>`.
This lets the [unit algebra](algebra.md) cancel matching factors.
`Rate::from_quantity` restores a chosen pair of endpoints. Keep a rate
when you need to distinguish two mappings that reduce to the same unit,
such as bytes per byte and messages per message.

See [declaring related types](declarations.md) for a rate that turns a
record count into a file region.
