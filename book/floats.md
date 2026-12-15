# Floating-point values

Use `f32` or `f64` for continuous measurements. For example, a transfer
monitor can keep its byte counter exact and use a float only for the
reported speed. These [core type aliases](core.md) need no optional features.

```rust
use sety::{Quantity, Rate, unit::{Byte, Mebi, Second}};

type ByteCount = Quantity<Byte, u64>;
type ElapsedSeconds = Quantity<Second, f64>;
type TransferSpeed = Rate<Mebi<Byte>, Second, f64>;

fn speed(bytes: ByteCount, elapsed: ElapsedSeconds) -> Option<TransferSpeed> {
    if !elapsed.is_finite() || elapsed.raw() <= 0.0 {
        return None;
    }
    let rate = Rate::from_pair(bytes.approx_to_f64(), elapsed);
    Some(rate.approx_to::<Mebi<Byte>, Second>())
}

let measured = speed(ByteCount::new(3_145_728), ElapsedSeconds::new(1.5)).unwrap();
assert_eq!(measured.to_string(), "2 MiB/s");
```

`Rate::from_pair` divides the amount by the count. Rust's float division
can return infinity or NaN, so the monitor rejects a bad sample interval
first.

## Three different changes

1. **Change precision.** Core quantities, positions and rates have
   `approx_to_f32` and `approx_to_f64`. Each casts directly from the
   stored scalar, including integers. For example, 16,777,217 becomes
   16,777,216 in `f32`. Widening `f32` to `f64` also supports `From`.
2. **Change units.** `approx_to` keeps the floating scalar. For a rate,
   supply both destination units. Sety reduces the relative scale first
   and evaluates it in `f64` before returning the chosen precision.
   A factor of one preserves the input. Other changes can lose precision.
3. **Choose an integer.** `try_round::<u32>(mode)` keeps the units and
   [rounds](rounding.md) the actual binary value. It returns `NonFinite`
   for infinity or NaN and `Overflow` when the rounded integer cannot fit.
   Both signed zeros give zero.

A [declared value](declarations.md) can use `into_core` for these
precision changes. If you approximate first and round afterwards, the
integer reflects the approximation.

## Calculate and compare

Floating values follow the primitive operations, including signed zero
and NaN. Use `is_finite` and `is_nan` when accepting measurements.
`min` and `max` follow Rust's float rules. Use `total_cmp` for a sorting
order that also covers NaNs. There is no float `Eq`, `Ord` or `Hash`.

- Quantities support `add`, `sub`, `neg`, `mul`, `div`, `rem` and `abs`.
  `count` divides two like quantities to produce a number.
- Positions use `add` and `sub` with a delta. `offset_from` returns the
  difference from another position. On core positions, `relative_to`
  and `anchored_at` change the [origin](positions.md).
- Quantities and positions have `abs_diff` and `float_midpoint`.
- Rates have `abs`, `apply` and `inverse`. On core values,
  `rate * count` and `amount / rate` give the same results as the last two.
- Core [products and composition](composition.md) use `product`,
  `quotient` and `compose` at matching precision.

The usual [core operators](arithmetic.md#operators-on-core-values)
are also available with floating semantics. Use integer coordinates for
ordered spans, alignment, indexing and atomic updates.
