# Rounding

Choose a direction based on what the integer will be used for.
A 9,000-byte backup needs three 4,096-byte blocks of storage.
Only two of those blocks will be full.

```rust
use sety::{Rounding, unit::Byte};

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

let bytes = ByteCount::new(9000);
let block = ByteCount::new(4096);
assert_eq!(bytes.checked_count(block, Rounding::Ceil), Some(3));
assert_eq!(bytes.checked_count(block, Rounding::Floor), Some(2));
```

The core exposes ten `Rounding` choices. An exact integer stays the same
under all of them.

## Choose a direction

| Mode | Direction | −2.3 | 2.3 |
| --- | --- | ---: | ---: |
| `Floor` | Down | −3 | 2 |
| `Ceil` | Up | −2 | 3 |
| `TowardZero` | Discard the fraction | −2 | 2 |
| `AwayFromZero` | Increase the magnitude | −3 | 3 |

For negative inputs, rounding down and discarding the fraction differ.
For example, a correction of −2.3 ticks lands at −3 with `Floor`.

## Choose the nearest integer

Every nearest mode maps 2.3 to 2 and 2.7 to 3. The suffix decides
only an exact tie.

| Mode | At a tie | −2.5 | 2.5 | 3.5 |
| --- | --- | ---: | ---: | ---: |
| `NearestEven` | Even neighbor | −2 | 2 | 4 |
| `NearestOdd` | Odd neighbor | −3 | 3 | 3 |
| `NearestFloor` | Lower neighbor | −3 | 2 | 3 |
| `NearestCeil` | Higher neighbor | −2 | 3 | 4 |
| `NearestTowardZero` | Smaller magnitude | −2 | 2 | 3 |
| `NearestAwayFromZero` | Larger magnitude | −3 | 3 | 4 |

For grid alignment, even and odd refer to the **step number**. At byte
10 on a four-byte grid, the nearer choices tie at steps 2 and 3.
`NearestEven` selects step 2, which is byte 8.

## What happens at a limit?

Rounding happens before the final range check. At 255.5 ticks, rounding
to the nearest even integer gives 256. A checked conversion to `u8`
reports overflow. A saturating conversion clamps it to 255.

An [exact conversion](conversions.md) rejects any fractional answer.
A [floating-point approximation](floats.md) may already have lost precision
before you round it. Keep an integer fraction intact until the last
operation whenever the exact tie matters.
