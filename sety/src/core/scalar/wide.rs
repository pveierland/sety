//! Exact products and quotients. Scalar magnitudes use native arithmetic
//! whenever the product fits, with extra limbs only for larger intermediates.
use ::core::cmp::Ordering;

use super::{
    Int, Rounding, UnsignedInt, abs_diff, cast, checked_add_unsigned, checked_sub_unsigned, cmp,
    identity, is_zero, primitive::dispatch_int, seal,
};
use crate::Error;

mod composition;
pub(crate) use composition::{common_sum, mixed_quotient, scaled_product};

mod division;
mod limbs;
#[cfg(test)]
mod tests;

use division::Division;
use limbs::Wide;

const _: () = assert!(usize::BITS >= 16 && usize::BITS <= 128);

#[derive(Clone, Copy)]
pub(super) enum Sign {
    Positive,
    Negative,
}

impl Sign {
    #[inline]
    const fn of<T: Int>(x: T) -> Self {
        if const { super::is_signed::<T>() } && matches!(cmp(x, T::ZERO), Ordering::Less) {
            Self::Negative
        } else {
            Self::Positive
        }
    }

    #[inline]
    const fn product(self, rhs: Self) -> Self {
        match (self, rhs) {
            (Self::Negative, Self::Positive) | (Self::Positive, Self::Negative) => Self::Negative,
            _ => Self::Positive,
        }
    }
}

// Sign extension and unsigned_abs also handle the signed minimum.
#[inline]
pub(crate) const fn magnitude<T: Int>(x: T) -> u128 {
    let bits = super::cast::bits(x);

    if const { super::is_signed::<T>() } {
        (bits as i128).unsigned_abs()
    } else {
        bits
    }
}

// Relative factors are coprime. Divide before multiplying so exact
// conversions never need a multi-limb intermediate.
#[inline]
pub(crate) const fn exact_product<T: Int, S: Int>(x: T, m: u128, d: u128) -> Result<S, Error> {
    let n = magnitude(x);

    if !n.is_multiple_of(d) {
        return Err(Error::Inexact);
    }

    match (n / d).checked_mul(m) {
        Some(v) => restore(Sign::of(x), v),
        None => Err(Error::Overflow),
    }
}

impl Wide {
    const fn narrow<T: Int>(self, sign: Sign) -> Result<T, Error> {
        if self.0[1] != 0 {
            return Err(Error::Overflow);
        }

        restore(sign, self.0[0])
    }
}

impl Division {
    const fn round(self, d: Wide, sign: Sign, mode: Option<Rounding>) -> Result<Wide, Error> {
        let q = self.quotient;
        let r = self.remainder;

        if r.0[0] == 0 && r.0[1] == 0 {
            return Ok(q);
        }

        let Some(mode) = mode else {
            return Err(Error::Inexact);
        };

        let half = r.cmp(d.sub(r));

        // A fractional result has a divisor of at least two, leaving a carry
        // bit.
        Ok(if mode.increment(sign, half, q.0[0] & 1 != 0) {
            q.add(Wide::ONE)
        } else {
            q
        })
    }
}

struct NativeDivision<U> {
    quotient: U,
    remainder: U,
}

impl<U: UnsignedInt> NativeDivision<U> {
    // d is nonzero. Keep the arithmetic at the source width, including in
    // unoptimized builds and on targets without native 64-bit division.
    #[inline]
    const fn new(n: U, d: U) -> Self {
        dispatch_int!(
            U,
            n,
            |a: P| {
                let b = identity::<_, P>(d);

                Self {
                    quotient: identity(a / b),
                    remainder: identity(a % b),
                }
            },
            {
                let _ = a;
                unreachable!()
            }
        )
    }

    #[inline]
    const fn round<S: Int>(self, d: U, sign: Sign, mode: Option<Rounding>) -> Result<S, Error> {
        let mut q = self.quotient;
        let r = self.remainder;

        if !is_zero(r) {
            let Some(mode) = mode else {
                return Err(Error::Inexact);
            };

            let half = cmp(r, super::sub(d, r));
            let odd = dispatch_int!(U, q, |a: P| a & 1 != 0);

            if mode.increment(sign, half, odd) {
                // A fractional quotient is strictly smaller than U::MAX.
                q = super::add(q, U::ONE);
            }
        }

        restore(sign, q)
    }

    #[inline]
    const fn floor_parts<Q: Int, R: Int>(self, d: U, sign: Sign, rem_sign: Sign) -> Option<(Q, R)> {
        let mut q = self.quotient;
        let mut r = self.remainder;

        if matches!(sign, Sign::Negative) && !is_zero(r) {
            q = super::add(q, U::ONE);
            r = super::sub(d, r);
        }

        match (restore(sign, q), restore(rem_sign, r)) {
            (Ok(q), Ok(r)) => Some((q, r)),
            _ => None,
        }
    }
}

impl NativeDivision<u128> {
    #[inline]
    const fn scaled(n: u128, d: u128) -> Self {
        if d.is_power_of_two() {
            Self {
                quotient: n >> d.trailing_zeros(),
                remainder: n & (d - 1),
            }
        } else if usize::BITS < 64 && (n | d) <= u32::MAX as u128 {
            let div = NativeDivision::new(n as u32, d as u32);

            Self {
                quotient: div.quotient as u128,
                remainder: div.remainder as u128,
            }
        } else if (n | d) <= u64::MAX as u128 {
            let div = NativeDivision::new(n as u64, d as u64);

            Self {
                quotient: div.quotient as u128,
                remainder: div.remainder as u128,
            }
        } else {
            Self::new(n, d)
        }
    }
}

#[inline]
const fn restore<T: Int, U: UnsignedInt>(sign: Sign, value: U) -> Result<T, Error> {
    let n = if const { <T::Unsigned as seal::Primitive>::ID == U::ID } {
        identity(value)
    } else {
        match cast::<_, T::Unsigned>(value) {
            Ok(x) => x,
            Err(e) => return Err(e),
        }
    };

    let result = match sign {
        Sign::Positive => checked_add_unsigned(T::ZERO, n),
        Sign::Negative => checked_sub_unsigned(T::ZERO, n),
    };

    match result {
        Some(x) => Ok(x),
        None => Err(Error::Overflow),
    }
}

#[inline]
pub(crate) const fn quotient<T: Int, S: Int>(
    x: T,
    d: T,
    mode: Option<Rounding>,
) -> Result<S, Error> {
    if is_zero(d) {
        return Err(Error::ZeroDivisor);
    }

    let sign = Sign::of(x).product(Sign::of(d));
    let divisor = abs_diff(d, T::ZERO);
    NativeDivision::new(abs_diff(x, T::ZERO), divisor).round(divisor, sign, mode)
}

#[inline]
pub(crate) const fn divide<T: Int>(x: T, d: T, mode: Rounding) -> Option<T> {
    match quotient(x, d, Some(mode)) {
        Ok(q) => Some(q),
        Err(_) => None,
    }
}

/// Single division shared by scaled conversion and the inner-span check.
pub(crate) struct Scaled<S> {
    pub(crate) value: Result<S, Error>,
    pub(crate) remainder: u128,
}

#[inline]
const fn floor_remainder(sign: Sign, r: u128, d: u128) -> u128 {
    if matches!(sign, Sign::Negative) && r != 0 {
        d - r
    } else {
        r
    }
}

#[inline]
pub(crate) const fn divide_ticks<T: Int, S: Int>(
    x: T,
    l: u128,
    mode: Option<Rounding>,
) -> Scaled<S> {
    let sign = Sign::of(x);

    // A denominator that fits permits division at the original width.
    // Otherwise the magnitude is strictly smaller than the denominator.
    if let Ok(d) = cast::<_, T::Unsigned>(l) {
        let division = NativeDivision::new(abs_diff(x, T::ZERO), d);
        let r = magnitude(division.remainder);

        return Scaled {
            value: division.round(d, sign, mode),
            remainder: floor_remainder(sign, r, l),
        };
    }

    let r = magnitude(x);

    let division = NativeDivision {
        quotient: 0u128,
        remainder: r,
    };

    Scaled {
        value: division.round(l, sign, mode),
        remainder: floor_remainder(sign, r, l),
    }
}

#[inline]
pub(crate) const fn scaled<T: Int, S: Int>(
    x: T,
    m: u128,
    l: u128,
    mode: Option<Rounding>,
) -> Scaled<S> {
    let sign = Sign::of(x);

    let n = magnitude(x);

    if let Some(product) = n.checked_mul(m) {
        let div = NativeDivision::scaled(product, l);
        let remainder = floor_remainder(sign, div.remainder, l);

        return Scaled {
            value: div.round(l, sign, mode),
            remainder,
        };
    }

    if l == 1 {
        return Scaled {
            value: Err(Error::Overflow),
            remainder: 0,
        };
    }

    scaled_wide(n, sign, m, l, mode)
}

// For an odd divisor no exact half exists. A single bias handles all
// nearest modes, while directed rounding uses either zero or d - 1.
#[inline(always)]
const fn odd_part(part: u128, d: u128, sign: Sign, mode: Rounding) -> u128 {
    use Rounding::*;

    let bias = match (mode, sign) {
        (TowardZero, _) | (Floor, Sign::Positive) | (Ceil, Sign::Negative) => 0,
        (AwayFromZero, _) | (Ceil, Sign::Positive) | (Floor, Sign::Negative) => d - 1,
        _ => d / 2,
    };

    (part + bias) / d
}

// Preconditions from the static grid: 1 < m < d <= u64::MAX and d odd.
// The biased part is at most (d - 1) * (m + 1), which fits in u128.
// Rounding a shrinking scale up gives at most x, so the sum fits too.
#[inline(always)]
pub(crate) const fn shrink_odd(x: u128, m: u128, d: u128, mode: Rounding) -> u128 {
    (x / d) * m + odd_part((x % d) * m, d, Sign::Positive, mode)
}

// Selected only for scale terms representable in u64.
#[inline]
pub(crate) const fn small_ratio<T: Int, S: Int>(
    x: T,
    m: u64,
    l: u64,
    mode: Option<Rounding>,
) -> Scaled<S> {
    scale_by_parts(magnitude(x), m as u128, l as u128, Sign::of(x), mode)
}

// Write x = q*l + r. The fractional product r*m fits u128 when both
// scale terms fit u64. Keep the quotient's parity for the tie rule and
// test exactness before reporting any overflow of the integral part.
#[inline]
const fn scale_by_parts<S: Int>(
    x: u128,
    m: u128,
    l: u128,
    sign: Sign,
    mode: Option<Rounding>,
) -> Scaled<S> {
    let q = x / l;
    let (whole, overflow) = q.overflowing_mul(m);
    let part = (x % l) * m;
    let r = part % l;
    let remainder = floor_remainder(sign, r, l);

    if r != 0 && mode.is_none() {
        return Scaled {
            value: Err(Error::Inexact),
            remainder,
        };
    }

    // Adding a bias before division avoids a second remainder test.
    // (l - 1) * m + (l - 1) fits u128 for two u64 terms. With an odd
    // divisor an exact half is impossible, so all nearest modes agree.
    use Rounding::*;

    let extra = match mode {
        Some(mode) if l & 1 != 0 => odd_part(part, l, sign, mode),
        None | Some(TowardZero) => part / l,
        Some(AwayFromZero) => part.div_ceil(l),
        Some(Floor) => {
            (part
                + if matches!(sign, Sign::Negative) {
                    l - 1
                } else {
                    0
                })
                / l
        }
        Some(Ceil) => {
            (part
                + if matches!(sign, Sign::Positive) {
                    l - 1
                } else {
                    0
                })
                / l
        }
        Some(mode) => {
            // For even divisors, share the division that gives both the
            // unrounded quotient and the remainder. Only ties need parity.
            let truncated = part / l;

            let odd = ((q & m) ^ truncated) & 1 != 0;
            truncated + mode.increment(sign, cmp(r, l - r), odd) as u128
        }
    };

    // For a shrinking scale even the rounded-up result is at most x.
    let value = if m <= l {
        restore(sign, whole + extra)
    } else if !overflow && let Some(sum) = whole.checked_add(extra) {
        restore(sign, sum)
    } else {
        Err(Error::Overflow)
    };

    Scaled { value, remainder }
}

#[cold]
const fn scaled_wide<S: Int>(
    x: u128,
    sign: Sign,
    m: u128,
    l: u128,
    mode: Option<Rounding>,
) -> Scaled<S> {
    let d = Wide::new(l);
    let div = Wide::product(x, m).div(d);
    let r = div.remainder.0[0];

    Scaled {
        value: match div.round(d, sign, mode) {
            Ok(q) => q.narrow(sign),
            Err(e) => Err(e),
        },
        remainder: floor_remainder(sign, r, l),
    }
}

#[inline]
pub(crate) const fn clamp_overflow<T: Int, S: Int>(x: T) -> S {
    bound(Sign::of(x))
}

const fn bound<T: Int>(sign: Sign) -> T {
    match sign {
        Sign::Negative => T::MIN,
        Sign::Positive => T::MAX,
    }
}

pub(crate) const fn product_le(a: u128, b: u128, c: u128, d: u128) -> bool {
    !matches!(
        Wide::product(a, b).cmp(Wide::product(c, d)),
        Ordering::Greater
    )
}

#[inline]
pub(crate) const fn apply<T: Int, S: Int>(rate: T, count: S) -> Result<T, Error> {
    if const { S::ID == T::ID } {
        return match super::checked_mul(rate, identity(count)) {
            Some(v) => Ok(v),
            None => Err(Error::Overflow),
        };
    }

    let sign = Sign::of(rate).product(Sign::of(count));

    if const { T::BITS + S::BITS <= 64 } {
        return restore(sign, (magnitude(rate) as u64) * (magnitude(count) as u64));
    }

    if const { T::BITS + S::BITS <= 128 } {
        return restore(sign, magnitude(rate) * magnitude(count));
    }

    match magnitude(rate).checked_mul(magnitude(count)) {
        Some(v) => restore(sign, v),
        None => Err(Error::Overflow),
    }
}

#[inline]
pub(crate) const fn saturating_apply<T: Int, S: Int>(rate: T, count: S) -> T {
    if const { S::ID == T::ID } {
        return super::saturating_mul(rate, identity(count));
    }

    match apply(rate, count) {
        Ok(x) => x,
        Err(_) => bound(Sign::of(rate).product(Sign::of(count))),
    }
}

#[inline]
pub(crate) const fn inverse<T: Int, S: Int>(
    amount: T,
    rate: T,
    m: u128,
    l: u128,
    mode: Option<Rounding>,
) -> Result<S, Error> {
    if m == 1 && l == 1 {
        return quotient(amount, rate, mode);
    }

    if is_zero(rate) {
        return Err(Error::ZeroDivisor);
    }

    let sign = Sign::of(amount).product(Sign::of(rate));

    if let Some(n) = magnitude(amount).checked_mul(m)
        && let Some(d) = magnitude(rate).checked_mul(l)
    {
        return NativeDivision::scaled(n, d).round(d, sign, mode);
    }

    let n = Wide::product(magnitude(amount), m);
    let d = Wide::product(magnitude(rate), l);
    wide_ratio(n, d, sign, mode)
}

#[cold]
const fn wide_ratio<T: Int>(
    n: Wide,
    d: Wide,
    sign: Sign,
    mode: Option<Rounding>,
) -> Result<T, Error> {
    match n.div(d).round(d, sign, mode) {
        Ok(q) => q.narrow(sign),
        Err(e) => Err(e),
    }
}

#[inline]
pub(crate) const fn ratio<T: Int, S: Int>(x: T, m: S, l: S, mode: Rounding) -> Option<T> {
    if is_zero(l) {
        return None;
    }

    let sign = Sign::of(x).product(Sign::of(m)).product(Sign::of(l));

    let result = if const { T::BITS + S::BITS <= 64 } {
        let n = (magnitude(x) as u64) * (magnitude(m) as u64);
        let d = magnitude(l) as u64;
        NativeDivision::new(n, d).round(d, sign, Some(mode))
    } else if const { T::BITS + S::BITS <= 128 } {
        let n = magnitude(x) * magnitude(m);
        let d = magnitude(l);
        NativeDivision::scaled(n, d).round(d, sign, Some(mode))
    } else if let Some(n) = magnitude(x).checked_mul(magnitude(m)) {
        let d = magnitude(l);
        NativeDivision::scaled(n, d).round(d, sign, Some(mode))
    } else {
        let n = Wide::product(magnitude(x), magnitude(m));
        wide_ratio(n, Wide::new(magnitude(l)), sign, Some(mode))
    };

    match result {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}

#[inline]
pub(crate) const fn split<T: Int>(x: T, k: u128) -> Option<(T, T::Unsigned)> {
    let sign = Sign::of(x);

    if let Ok(d) = cast::<_, T::Unsigned>(k) {
        return NativeDivision::new(abs_diff(x, T::ZERO), d).floor_parts(d, sign, Sign::Positive);
    }

    NativeDivision {
        quotient: 0u128,
        remainder: magnitude(x),
    }
    .floor_parts(k, sign, Sign::Positive)
}

#[inline]
pub(crate) const fn inverse_split<T: Int, S: Int>(amount: T, rate: T) -> Option<(S, T)> {
    if is_zero(rate) {
        return None;
    }

    let rate_sign = Sign::of(rate);
    let sign = Sign::of(amount).product(rate_sign);
    let d = abs_diff(rate, T::ZERO);
    NativeDivision::new(abs_diff(amount, T::ZERO), d).floor_parts(d, sign, rate_sign)
}

pub(crate) const fn quantize<T: Int>(x: f64, mode: Rounding) -> Result<T, Error> {
    if !x.is_finite() {
        return Err(Error::NonFinite);
    }

    if x == 0.0 {
        return Ok(T::ZERO);
    }

    let sign = if x < 0.0 {
        Sign::Negative
    } else {
        Sign::Positive
    };

    let bits = x.abs().to_bits();
    let exponent = (bits >> 52) as i32 - 1023;
    let mantissa = (bits & ((1 << 52) - 1)) | (1 << 52);

    if exponent >= T::BITS as i32 {
        return Err(Error::Overflow);
    }

    let magnitude = if exponent >= 52 {
        (mantissa as u128) << (exponent - 52)
    } else if exponent < -1 {
        mode.increment(sign, Ordering::Less, false) as u128
    } else {
        // The binary point splits the significand into a whole part and
        // at most 53 remainder bits, including the exact 0.5 tie.
        let shift = 52 - exponent;

        let q = mantissa >> shift;
        let r = mantissa & ((1 << shift) - 1);
        let increment = r != 0 && mode.increment(sign, cmp(r, 1u64 << (shift - 1)), q & 1 != 0);
        (q + increment as u64) as u128
    };

    restore(sign, magnitude)
}
