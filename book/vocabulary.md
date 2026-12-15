# Sharing a catalog

A catalog can be an ordinary Rust module. Export the names that describe
your data and reuse them in the decoder, storage layer and user interface.
There is no registration step. A unit declared by an application works
anywhere a compatible library unit would work.

## Put the clock definition next to its types

Suppose a video format stores timestamps at 90,000 ticks per second.
Some records use a 32-bit counter and others use 64 bits. The decoder
needs the original representation. The player needs elapsed time.

The clock, its timestamp widths and the
origin of a track are all part of the format's vocabulary.

```rust
mod video {
    use sety::unit::Second;

    sety::type_set!(pub ClockWidths = [u32, u64]);

    #[sety::unit(of = Second, factor(1, 90_000), symbol = "ticks")]
    pub struct ClockTick;

    #[sety::frame(of = ClockTick)]
    pub struct Track;

    #[sety::quantity(unit = ClockTick, repr = ClockWidths)]
    pub struct TickCount<T>(T);

    #[sety::position(frame = Track, delta = TickCount<T>, repr = inherit)]
    pub struct Timestamp<T = u64>(T);
}

use core::time::Duration;
use video::Timestamp;

let start = Timestamp::new(90_000_u32);
let end = Timestamp::new(135_000_u32);
let elapsed = end.checked_distance_from(start).unwrap();
let time = elapsed.into_core().try_to_duration().unwrap();
assert_eq!(time, Duration::from_millis(500));
```

The player never needs the number 90,000. It only needs to know that
the difference between timestamps measures time. The same
[duration conversion](duration.md) also works on a quantity measured
in `Milli<Second>` from the built-in catalog.

## What can a catalog contain?

| You want to share | Define or export |
| --- | --- |
| A thing you count | An [independent unit](units.md) with its own identity |
| A fixed relationship | A [derived unit](units.md#give-an-existing-measurement-a-different-tick) or [formula](algebra.md) |
| A multiplier reusable across units | A [prefix](catalog.md#add-a-prefix) with a factor and spelling |
| A coordinate system | A [frame](positions.md) |
| A choice of primitive representations | A [type set](sets.md) |
| A role or related roles | [Quantities, positions, spans and rates](declarations.md) |
| A reporting convention | A typed [name or spelling](symbols.md) |
| A model with its own row indices | An [element unit](indexing.md) and position |
| A type for names or keys | A [string view](strings.md), optional owners and [validator](validation.md) |

All of these are first-class parts of your API. The built-in entries
are conveniences. You can publish your own entries in a shared crate
and re-export them with `pub use`. A custom prefix or label is an
explicit display choice, so adding it cannot silently change another
module's output.

## Share the right identity

Import the original declaration when two components must agree.
Two teams declaring separate units named `Packet` have created two
different units. Two teams deriving exactly the same tick from `Second`
have created equal units. Use distinct declared roles if those equal
ticks serve different purposes.

The extension points have boundaries. Type sets choose among the supported
[primitive scalars](generic.md#scalar-bounds). Unit factors are positive
rationals and powers are integers. Rounding modes are fixed. For an
application-specific policy, write a function or method on a type you
own and use the library operations inside it.
