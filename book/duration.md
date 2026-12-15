# Duration

You can convert between Rust's `core::time::Duration` and any integer
[quantity](quantities.md) whose unit has base `Second`. Choose an exact
conversion or a rounding mode in either direction. These conversions
need no optional features, allocator or clock.

## Decode a hardware timeout

A timer that ticks 1,024 times per second has a fractional number of
nanoseconds in one tick. To wait at least one tick, round up.

```rust
use core::time::Duration;
use sety::{Error, Quantity, Rounding, unit::Second};

#[sety::unit(of = Second, factor(1, 1024))]
struct TimerTick;

type Ticks = Quantity<TimerTick, u32>;
let timeout = Ticks::ONE;
assert_eq!(timeout.try_to_duration(), Err(Error::Inexact));
let wait = timeout.try_round_to_duration(Rounding::Ceil).unwrap();
assert_eq!(wait, Duration::from_nanos(976_563));

let ticks = Ticks::try_from_duration(Duration::from_millis(250)).unwrap();
assert_eq!(ticks.raw(), 256);
```

## Choose the boundary rule

| Direction | Require an exact count | Allow rounding |
| --- | --- | --- |
| Quantity to `Duration` | `value.try_to_duration()` | `value.try_round_to_duration(mode)` |
| `Duration` to quantity | `Ticks::try_from_duration(d)` | `Ticks::try_round_from_duration(d, mode)` |

These methods work in [constants](constants.md). `TryFrom` in either
direction provides the exact operation at runtime. Any [user-defined
time unit](units.md) with base `Second` can participate.

`Duration` measures nonnegative time with nanosecond resolution. Sety
uses the complete duration, including its subsecond part. Exact
conversion rejects a fractional destination tick with `Inexact`.
The rounded methods apply the chosen [mode](rounding.md) before checking
the range. A tiny negative interval can round to zero. A negative final
duration gives `Overflow`.

For a declared time quantity, use `into_core` before converting or
`from_core` after conversion. For an instant, calculate a difference
from another [position](positions.md) first. For a float, choose the
time unit and [round to an integer](floats.md) explicitly.
