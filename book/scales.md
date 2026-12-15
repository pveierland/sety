# Scale factors and common ticks

A **scale** tells you how large a tick is relative to its base.
A byte has base `Bit` and scale eight. A millisecond has base `Second`
and scale one thousandth. Both parts are available through `sety::Unit`.

## Add readings from two clocks

Suppose one timer reports steps of six milliseconds and another reports
steps of ten. Their largest shared tick is two milliseconds. You can add
durations on this grid without rounding either input.

```rust
use sety::{Quantity, ops::try_add_common, unit::{Common, Milli, Second}};

#[sety::unit(of = Milli<Second>, factor(6))]
struct FastTick;
#[sety::unit(of = Milli<Second>, factor(10))]
struct SlowTick;

type FastCount = Quantity<FastTick, u32>;
type SlowCount = Quantity<SlowTick, u32>;
type CombinedCount = Quantity<Common<FastTick, SlowTick>, u32>;

let fast = FastCount::new(3);
let slow = SlowCount::new(2);
let sum: CombinedCount = try_add_common(fast, slow).unwrap();
assert_eq!(sum.raw(), 19);
assert_eq!(sum.try_to::<Milli<Second>, u32>().unwrap().raw(), 38);
```

`Common<A, B>` works for rational scales of the same dimension. Each input
tick is a whole number of common ticks. `try_add_common` keeps the shared
integer scalar. It checks the combined result for overflow. A required
multiplier too large for `u128` gives `ScaleTooWide` unless its count is zero.

## Choose a factor or power

No feature is needed. Use a literal macro when your number falls outside
the convenient short forms.

| Short form | Directly available numbers | Full literal form |
| --- | --- | --- |
| `Factor<N, D>` | Each term from 1 through 128, plus 256, 512, 3600, 4096, 10000, 65536, 86400 and [prefix](catalog.md) terms | `sety::factor!(N, D)` |
| `Power<U, K>` | −16 through 16, plus 32, 64 and 128 | `sety::power!(U, K)` |

A missing denominator means one. Factor terms are positive `u64`
literals. Exponents are signed `i32` literals. Use decimal, hex, octal
or binary, with optional separators and matching suffixes. The macros
and `factor(n, d)` in declarations require literals. The short forms
also accept const expressions with available entries.

For const parameters, require `Fraction<N, D>: KnownFactor` or
`U: Raise<K>` from `sety::unit`. A generic factor can instead be any
`Unit<Base = One>`. The short table places no limit on the units you
can define.

## Inspect a tick

`Unit::Base` removes the scale. It implements `BaseUnit`, the trait for
units with scale one. `Unit::Scale` gives the dimensionless multiplier.
`Unit::RATIO` gives the same scale as an optional [numeric ratio](fractions.md).

When either reduced term exceeds `u128`, `RATIO` is `None`. The unit still
exists. Conversions cancel common factors before checking the remaining
scale. For example, a tick of 7¹⁰⁰⁰ is exactly seven ticks of 7⁹⁹⁹, even
though neither power fits. See [conversion limits](conversions.md).
