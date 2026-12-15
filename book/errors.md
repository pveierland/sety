# Handling errors

If the program fails to compile, see [understanding a type error](diagnostics.md).
For runtime errors, start by deciding whether the caller needs to know
*why* an operation failed. A capacity check often needs only yes or no. A decoder
may need to distinguish an incomplete byte from a field that is too large.

```rust
use sety::{Error, convert::ConvertExt, unit::{Bit, Byte}};

#[sety::quantity(unit = Bit)]
struct BitCount(u32);

#[sety::quantity(unit = Byte)]
struct ByteCount(u16);

fn byte_field(bits: BitCount) -> Result<u16, &'static str> {
    match bits.try_exact_into::<ByteCount>() {
        Ok(bytes) => Ok(bytes.raw()),
        Err(Error::Inexact) => Err("field ends inside a byte"),
        Err(Error::Overflow) => Err("field is too large for the header"),
        Err(_) => Err("cannot encode field"),
    }
}

assert_eq!(byte_field(BitCount::new(16)), Ok(2));
assert_eq!(byte_field(BitCount::new(10)), Err("field ends inside a byte"));
```

`sety::Error` is non-exhaustive. Keep a fallback arm when matching it.
It implements `Display` and `core::error::Error` without allocation.

## Read a method name

- `checked_` arithmetic returns `Option`. A failed precondition or an
  unrepresentable answer gives `None`.
- `try_` operations commonly return `Result`. A constructor or conversion
  supplies an error describing the failure.
- `saturating_` clamps after computing and rounding the result.
  Wrapping updates are explicit on [atomic cells](atomic.md).
- Infallible integer conversions either preserve the value exactly or
  name their rounding. `approx_` methods and ordinary floating arithmetic
  can lose precision.

Some operations have a more useful failure value. An atomic update can
return the observed word. A [table](tables.md) can return the original
vector. A [validator](validation.md) can supply an application error.

## Error reference

| Variant | What to check |
| --- | --- |
| `Overflow` | Scalar width, signedness or representable endpoint |
| `Inexact` | Fractional target tick in an exact operation |
| `Reversed` | End precedes start |
| `NoGridPoint` | No target boundary inside the requested interval |
| `ZeroDivisor` | Count or rate used as a divisor |
| `InvalidRatio` | Zero term in a positive ratio |
| `EmptySymbol` | Empty static label or symbol |
| `NonFinite` | NaN or infinity used for integer rounding |
| `InvalidOrdinal` | Nonpositive ordinal or negative coordinate |
| `ScaleTooWide` | Relative scale exceeds the operation's precision |
| `InvalidValue` | Application content check failed |

## Panics to plan for

Integer operators and `Sum` check overflow even in release builds.
Division and remainder also check zero divisors and signed minimum
with −1. Reversed `Ord::clamp` bounds, failed brackets, a traversal count
too large for `usize` and invalid atomic orderings panic.
`sety::unwrap` panics on an error. Use it for established invariants,
such as a checked [constant](constants.md). For external input, propagate
errors or handle them explicitly.
