# Integer arithmetic

Use checked arithmetic when an input can be too large or too small.
For example, subtract the header before deciding how many bytes fit
in a packet. A packet smaller than its header is invalid.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u16);

fn payload_capacity(packet: ByteCount, header: ByteCount) -> Option<ByteCount> {
    packet.checked_sub(header)
}

let header = ByteCount::new(20);
assert_eq!(payload_capacity(ByteCount::new(1500), header), Some(ByteCount::new(1480)));
assert_eq!(payload_capacity(ByteCount::new(12), header), None);
```

Here `checked_sub` lets the caller reject the packet. Using `saturating_sub`
would treat a malformed packet as an empty payload.

## Addition, subtraction and signs

A quantity takes another quantity of the same type. A position takes
its displacement. Both support the following choices.

| Operand | Fail on overflow | Clamp on overflow |
| --- | --- | --- |
| Usual displacement | `checked_add`, `checked_sub` | `saturating_add`, `saturating_sub` |
| Signed displacement | `checked_add_signed`, `checked_sub_signed` | `saturating_add_signed`, `saturating_sub_signed` |
| Unsigned distance | `checked_add_unsigned`, `checked_sub_unsigned` | `saturating_add_unsigned`, `saturating_sub_unsigned` |

Signed and unsigned partners have the same width. For example, a
`u32` offset can move by an `i32` correction. See [partner
declarations](families.md) for local names.

For signed quantities, `is_negative` tests the sign. `checked_neg` and
`checked_abs` fail at the signed minimum. `unsigned_abs` always fits.
For a difference between two inputs, see [quantities](quantities.md)
or [positions](positions.md).

## Multiply and divide

- `checked_mul(n)` multiplies a quantity by a scalar. `saturating_mul`
  clamps the result.
- `checked_div(n, mode)` divides by a scalar and returns a quantity.
  `checked_count(step, mode)` divides by another quantity and returns
  a scalar. Both reject zero divisors and unrepresentable answers.
- `checked_rem_floor` and `checked_rem_toward_zero` return a quantity.
  For −7 divided by 4 the remainders are 1 and −3 respectively. They
  can return zero for signed `MIN` divided by −1 because the remainder
  fits even though the quotient does not.

For unit-changing products and quotients see [composition](composition.md).
For a fraction of the original amount see [proportions](fractions.md).

## Compare and accumulate

Integer quantities, positions and rates have `min`, `max` and `const_cmp`.
`checked_clamp(lo, hi)` returns `None` if the bounds are backwards.
Rust's `Ord::clamp` panics on reversed bounds.

Use `a.midpoint(b, mode)` for quantities or positions. It rounds the
mathematical average once, even if the sum would overflow.
`ByteCount::checked_sum` checks each running sum from zero. For example,
summing 127, 1 and −1 in an `i8` fails at the second input. Pass
`values.iter().copied()` for borrowed values.

## Operators on core values

[Declared types](customization.md) use named methods by default. You can
opt into operators. The [core types](core.md) provide the following set.
Integer operators panic on overflow in both debug and release builds.
Use them when a violated bound is a programming error.

| Expression | Result |
| --- | --- |
| Quantity + quantity | Quantity |
| Position + quantity | Position |
| Quantity × scalar, scalar × quantity, quantity / scalar | Quantity |
| Quantity / quantity | Scalar |
| Quantity % quantity | Quantity |
| Signed quantity − quantity, negated signed quantity | Quantity |
| Signed position − quantity | Position |
| Signed position − position | Quantity |

Assignments are available when the result keeps the left type.
`Sum` accepts quantities by value or reference. Division truncates toward
zero. Both `/` and `%` panic on a zero divisor and on signed `MIN` with −1.
Use named methods for unsigned subtraction. Ordinary operations require
matching types. [Cast](casts.md) different widths explicitly.

Generic code can require just one [checked operation](generic.md).
