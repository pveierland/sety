# Fractions and proportions

To reserve three quarters of a capacity, multiply and divide as one
operation. This avoids rounding the fraction to zero or overflowing an
intermediate product. Here the capacity fits in `u16`, but multiplying
it by three would overflow.

```rust
use sety::{Rounding, numerator, unit::Byte};

#[sety::quantity(unit = Byte)]
struct ByteCount(u16);

let capacity = ByteCount::new(60_000);
let share = numerator(3).over(4);
let reserved = capacity.checked_scale(share, Rounding::Floor).unwrap();
assert_eq!(reserved, ByteCount::new(45_000));
```

`checked_scale` takes two terms of the same scalar type as the receiver.
It returns a quantity in the original unit.

## Apportion work from measured counts

A progress report might estimate bytes processed from a count of completed
records. If the records vary in size, this is an estimate. The calculation
itself rounds only once.

```rust
use sety::{Rounding, numerator, unit::Byte};

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::quantity(unit = Self)]
struct RecordCount(u32);

let total = ByteCount::new(10_000);
let done = RecordCount::new(2);
let records = RecordCount::new(3);
let progress = numerator(done).over(records).into_core();
let estimate = total.checked_proportion(progress, Rounding::Floor);
assert_eq!(estimate, Some(ByteCount::new(6666)));
```

`checked_proportion` takes two core quantities with matching units and
integer types. Their unit cancels. For declared counts, use
`numerator(done).over(records).into_core()` to check both roles before
converting the pair. In a stable constant convert each term first.

Both methods return `None` for a zero denominator or an out-of-range
[rounded result](rounding.md). A zero numerator is valid. Signed terms
can express negative adjustments.

## Store a reusable positive ratio

`numerator(x)` creates a `Numerator<T>`. Calling `over(y)` keeps the two
original values in `Terms<T>`. Read them with `numerator()` and
`denominator()`. This pair can even hold a zero denominator until an
operation checks it.

Use `Ratio` for a reduced positive fraction with `u128` terms. It is also
the type used to inspect a [unit scale](scales.md).

```rust
use sety::{Ratio, numerator};

let playback = numerator(48_000).over(44_100).try_ratio().unwrap();
assert_eq!((playback.numerator(), playback.denominator()), (160, 147));
assert_eq!(playback.checked_mul(playback.recip()), Some(Ratio::ONE));
```

`Terms<u128>::try_ratio` and `Ratio::try_from_integer` reject zero
with `InvalidRatio`. `terms` returns the reduced pair. `recip` exchanges
the terms. `checked_mul` and `checked_div` cancel factors before checking
that the reduced result fits. Compare ratios with ordinary ordering or
`const_cmp` in constants. To give the two sides separate units, use a
[rate](rates.md).
