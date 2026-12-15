# Quantities

A quantity tells you how much of something you have. If a buffer holds
1,024 bytes and 960 are in use, how many bytes can you still write?

Declare a `ByteCount` that you can use for
both the capacity and the occupied space.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

let capacity = ByteCount::new(1024);
let used = ByteCount::new(960);
let free = capacity.checked_sub(used).unwrap();
assert_eq!(free, ByteCount::new(64));
assert_eq!(free.checked_sub(ByteCount::new(80)), None);
```

Read the declaration in two parts. `unit = Byte` states what you count.
The field `u64` states how you store the count. Only the number occupies
space in the buffer metadata.

`new` attaches meaning to a number. `raw` extracts that number in the
same unit. If the input means bits, first construct a bit count and
[convert it](conversions.md). `ByteCount::new(8)` always means eight bytes.

## Counts and differences

`ZERO`, `ONE` and `is_zero()` use the quantity's own unit. One kibibyte
is one tick of `Kibi<Byte>`. Integer quantities also have `MIN` and `MAX`.

For integer counts, choose the difference that answers your question.

- **Is there enough?** `capacity.checked_sub(used)` detects a shortfall for
  unsigned counts. `saturating_sub` reports zero in that case.
- **How far apart?** `capacity.abs_diff(used)` always returns an unsigned
  quantity. The order of the operands does not matter.
- **By how much did it change?** `used.checked_signed_diff(capacity)`
  gives a signed quantity of the same width if the answer fits.

Adding two byte counts produces a byte count. Dividing one by another gives
a number. For the full operator set, see [integer arithmetic](arithmetic.md)
or [floating-point values](floats.md).

The [core representation](core.md) of `ByteCount` is `Quantity<Byte, u64>`.
If two byte counts have different jobs, give them separate
[declared types](declarations.md). If the number describes where something
starts, use a [position](positions.md).
