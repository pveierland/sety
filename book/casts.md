# Changing representation

A cast keeps the unit, frame and role. It changes how many bits store
the count or whether the integer is signed. A common use is checking a
wide internal counter before writing a smaller protocol field.

```rust
use sety::{Error, unit::Byte};

#[sety::quantity(unit = Byte, repr = [u16, u64])]
struct PayloadBytes<T = u64>(T);

fn length_field(size: PayloadBytes) -> Result<[u8; 2], Error> {
    Ok(size.try_cast::<u16>()?.raw().to_be_bytes())
}

assert_eq!(length_field(PayloadBytes::new(512)), Ok([2, 0]));
assert_eq!(length_field(PayloadBytes::new(65_536)), Err(Error::Overflow));
```

`PayloadBytes` is a [family](families.md) with two allowed widths. Here
`PayloadBytes` means `PayloadBytes<u64>` by default. The conversion returns
`PayloadBytes<u16>` before `raw` extracts the integer for encoding.

## Pick the guarantee

| Need | Method | Standard conversion |
| --- | --- | --- |
| Every source value fits | `cast::<u64>()` | `into()` |
| This specific value must fit | `try_cast::<u16>()` | `try_into()` |
| Clip to the nearest endpoint | `saturating_cast::<u16>()` | Use the method |

Core integer quantities, positions, rates and `CoreSpan` have `cast` and
`try_cast` without features. A span checks both endpoints. Saturating
casts are for the three scalar-backed core types. Clipping endpoints
could silently change the region.

Integer [families](families.md) have `cast` and `try_cast` within their
selected set even if they opt out of standard conversions. The methods
work in constants and let you name the destination scalar directly.
A `Span<P>` can be converted with a [destination type](conversions.md).
Use `into_core` for operations specific to the core.

## Portable widening

`T: WidensTo<S>` means identity or a portable integer widening. For
distinct types this follows Rust's integer `From` pairs. Same-sign fixed
integers can widen. An unsigned fixed integer can become a strictly
wider signed integer. Signed to unsigned needs a check.

Only `u8`, `u16` and `usize` widen to `usize`. Only `i8`, `i16`, `u8` and
`isize` widen to `isize`. Going from a pointer-sized integer to a
fixed width always uses a checked conversion, even on a host where the
value clearly fits.

A standard widening also supports `TryFrom` with `Infallible`. Other
integer pairs use `sety::Error::Overflow` on failure.

## Host indices

On integer core quantities and positions, `try_to_usize` and
`try_from_usize` check the actual number. `to_usize` and `from_usize`
require a portable widening in the corresponding direction.
For spans, `try_to_usize_range` and `to_usize_range` convert both bounds.
A number that fits `usize` can still be outside a [slice](indexing.md).

See [floating-point values](floats.md) for precision changes and
[unit conversions](conversions.md) when a tick changes size.
