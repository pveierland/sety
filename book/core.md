# Using the core directly

Sety provides a general Rust type for each kind of numeric value. You can
use these types directly with no optional features. You can also use them
inside an operation on a type you declared.

## Name a core type with an alias

For a small reader that needs a single kind of byte count, a Rust alias
gives the measurement a short name.

```rust
use sety::{Frame, Position, Quantity, Span, unit::{Bit, Byte}};

struct File;
impl Frame for File { type Base = Bit; }

type ByteCount = Quantity<Byte, u64>;
type FileOffset = Position<File, Byte, u64>;
type FileRegion = Span<FileOffset>;

let start = FileOffset::new(4096);
let region = FileRegion::try_from_start_len(start, ByteCount::new(512)).unwrap();
assert_eq!(region.end(), FileOffset::new(4608));
```

The frame selects the base unit of its coordinates. Both bits and bytes
have base `Bit`, so `File` can support either tick. Each position still
specifies which tick it uses.

| A name you might give a field | Core type |
| --- | --- |
| `ByteCount` | `Quantity<Byte, u64>` |
| `FileOffset` | `Position<File, Byte, u64>` |
| `FileRegion` | `CoreSpan<File, Byte, u64>` |
| `BytesPerSecond` | `Rate<Byte, Second, u64>` |

`Span<FileOffset>` stores an ordered pair of endpoints and keeps the exact
position type. `CoreSpanOf<FileOffset>` names the underlying `CoreSpan`.

## Keep separate roles at the boundary

Two aliases of `Quantity<Byte, u64>` are interchangeable. Use declarations
for roles that must stay distinct. A declared quantity can still use core
operations, such as a [duration conversion](duration.md).

```rust
use core::time::Duration;
use sety::unit::{Milli, Second};

#[sety::quantity(unit = Milli<Second>)]
struct RetryDelay(u32);

impl RetryDelay {
    fn as_duration(self) -> Result<Duration, sety::Error> {
        self.into_core().try_to_duration()
    }
}

let delay = RetryDelay::new(250);
assert_eq!(delay.as_duration().unwrap(), Duration::from_millis(250));
```

`into_core()` retains the unit, frame where applicable and scalar.
`from_core()` restores a chosen compatible name. Neither changes the count.
Use `raw()` when a caller actually needs the primitive number.

For functions that preserve whichever type the caller supplies, see
[generic code](generic.md). For a different tick or width, use an
[explicit conversion](conversions.md).
