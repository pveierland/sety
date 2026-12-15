//! Integer kernels shared by quantity and rate composition.
use super::*;

#[inline]
pub(crate) const fn mixed_quotient<T: Int, S: Int>(
    x: T,
    y: S,
    mode: Option<Rounding>,
) -> Result<T, Error> {
    if const { T::ID == S::ID } {
        return quotient(x, identity(y), mode);
    }

    if is_zero(y) {
        return Err(Error::ZeroDivisor);
    }

    let sign = Sign::of(x).product(Sign::of(y));

    if const { T::BITS <= 64 && S::BITS <= 64 } {
        let divisor = magnitude(y) as u64;
        NativeDivision::new(magnitude(x) as u64, divisor).round(divisor, sign, mode)
    } else {
        let divisor = magnitude(y);
        NativeDivision::scaled(magnitude(x), divisor).round(divisor, sign, mode)
    }
}

#[inline]
pub(crate) const fn scaled_product<T: Int, S: Int>(
    x: T,
    y: S,
    m: u128,
    l: u128,
    mode: Option<Rounding>,
) -> Result<T, Error> {
    if m == 1 && l == 1 {
        return apply(x, y);
    }

    let sign = Sign::of(x).product(Sign::of(y));
    let a = magnitude(x);
    let b = magnitude(y);

    if let Some(ab) = a.checked_mul(b) {
        if T::BITS + S::BITS > 128 && l > 1 && m <= u64::MAX as u128 && l <= u64::MAX as u128 {
            return scale_by_parts(ab, m, l, sign, mode).value;
        }

        if let Some(n) = ab.checked_mul(m) {
            return NativeDivision::scaled(n, l).round(l, sign, mode);
        }

        let n = Wide::product(ab, m);
        return wide_ratio(n, Wide::new(l), sign, mode);
    }

    scaled_product_wide(a, b, m, l, sign, mode)
}

// If a 384-bit numerator has a nonzero top limb, even division by
// u128::MAX cannot shrink it into the result. In the exact case the
// remainder still matters. Since m and l are coprime, l divides a*b*m
// exactly when it divides a*b. This avoids a third limb in the divider.
#[cold]
const fn scaled_product_wide<T: Int>(
    a: u128,
    b: u128,
    m: u128,
    l: u128,
    sign: Sign,
    mode: Option<Rounding>,
) -> Result<T, Error> {
    let ab = Wide::product(a, b);
    let d = Wide::new(l);

    if m == 1 {
        return wide_ratio(ab, d, sign, mode);
    }

    let mut n = Wide::product(ab.0[0], m);

    if let Some(hi) = ab.0[1].checked_mul(m)
        && let Some(sum) = hi.checked_add(n.0[1])
    {
        n.0[1] = sum;
        return wide_ratio(n, d, sign, mode);
    }

    if mode.is_none() && l != 1 && ab.div(d).remainder.0[0] != 0 {
        Err(Error::Inexact)
    } else {
        Err(Error::Overflow)
    }
}

pub(crate) fn common_sum<T: Int>(x: T, y: T, m: u128, n: u128) -> Result<T, Error> {
    if m == 1 && n == 1 {
        return super::super::checked_add(x, y).ok_or(Error::Overflow);
    }

    let left = Sign::of(x);
    let right = Sign::of(y);
    let a = magnitude(x);
    let b = magnitude(y);

    // Equal signs cannot cancel. Checking each term before addition
    // rejects even a carry out of bit 255 without truncating it.
    if matches!(left.product(right), Sign::Positive) {
        let x = a.checked_mul(m).ok_or(Error::Overflow)?;
        let y = b.checked_mul(n).ok_or(Error::Overflow)?;
        return restore(left, x.checked_add(y).ok_or(Error::Overflow)?);
    }

    if let (Some(x), Some(y)) = (a.checked_mul(m), b.checked_mul(n)) {
        return if x >= y {
            restore(left, x - y)
        } else {
            restore(right, y - x)
        };
    }

    let x = Wide::product(a, m);
    let y = Wide::product(b, n);

    match x.cmp(y) {
        Ordering::Less => y.sub(x).narrow(right),
        _ => x.sub(y).narrow(left),
    }
}
