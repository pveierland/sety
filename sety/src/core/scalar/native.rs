use ::core::cmp::Ordering;

use super::{
    primitive::{dispatch, dispatch_int},
    *,
};

pub(crate) const fn is_pointer<T: Int>() -> bool {
    matches!(T::TAG, Tag::Usize | Tag::Isize)
}

#[inline]
pub(crate) const fn is_signed<T: Int>() -> bool {
    matches!(
        T::TAG,
        Tag::I8 | Tag::I16 | Tag::I32 | Tag::I64 | Tag::I128 | Tag::Isize
    )
}

#[inline]
pub(crate) const fn is_zero<T: Scalar>(x: T) -> bool {
    dispatch!(T, x, |a: P| a == P::ZERO)
}

#[inline]
pub(crate) const fn cmp<T: Int>(x: T, y: T) -> Ordering {
    dispatch_int!(T, x, |a: P| {
        let b = identity::<_, P>(y);

        if a < b {
            Ordering::Less
        } else if a > b {
            Ordering::Greater
        } else {
            Ordering::Equal
        }
    })
}

#[inline]
pub(crate) const fn min<T: Scalar>(x: T, y: T) -> T {
    dispatch!(
        T,
        x,
        |a: P| if a < identity::<_, P>(y) { x } else { y },
        if a < identity::<_, P>(y) { x } else { y },
        identity(a.min(identity(y)))
    )
}

#[inline]
pub(crate) const fn max<T: Scalar>(x: T, y: T) -> T {
    dispatch!(
        T,
        x,
        |a: P| if a > identity::<_, P>(y) { x } else { y },
        if a > identity::<_, P>(y) { x } else { y },
        identity(a.max(identity(y)))
    )
}

#[inline]
pub(crate) const fn abs_diff<T: Scalar>(x: T, y: T) -> T::Magnitude {
    dispatch!(
        T,
        x,
        |a: P| identity(a.abs_diff(identity(y))),
        identity(a.abs_diff(identity(y))),
        identity((a - identity::<_, P>(y)).abs())
    )
}

// Once the scalar is known, each checked or saturating operation reduces
// to one primitive call. Keep that path free of extra debug forwarding calls.
macro_rules! binary {
    ($checked:ident, $sat:ident, $op:ident, $symbol:tt) => {
        #[inline(always)]
        pub(crate) const fn $checked<T: Int>(x: T, y: T) -> Option<T> {
            dispatch_int!(T, x, |a: P| match a.$checked(identity(y)) {
                Some(v) => Some(identity(v)),
                None => None,
            })
        }

        #[inline(always)]
        pub(crate) const fn $sat<T: Int>(x: T, y: T) -> T {
            dispatch_int!(T, x, |a: P| identity(a.$sat(identity(y))))
        }

        #[track_caller]
        #[inline]
        pub(crate) const fn $op<T: Scalar>(x: T, y: T) -> T {
            dispatch!(
                T, x,
                |a: P| identity(a.$checked(identity(y)).expect("integer overflow")),
                identity(a.$checked(identity(y)).expect("integer overflow")),
                identity(a $symbol identity::<_, P>(y))
            )
        }
    };
}

binary!(checked_add, saturating_add, add, +);
binary!(checked_sub, saturating_sub, sub, -);
binary!(checked_mul, saturating_mul, mul, *);

macro_rules! mixed {
    ($checked:ident,$sat:ident,$rhs:ty,$unsigned:ident,$signed:ident,$usat:ident,$ssat:ident) => {
        #[inline]
        pub(crate) const fn $checked<T: Int>(x: T, y: $rhs) -> Option<T> {
            dispatch_int!(
                T,
                x,
                |a: P| match a.$unsigned(identity(y)) {
                    Some(v) => Some(identity(v)),
                    None => None,
                },
                match a.$signed(identity(y)) {
                    Some(v) => Some(identity(v)),
                    None => None,
                }
            )
        }

        #[inline]
        pub(crate) const fn $sat<T: Int>(x: T, y: $rhs) -> T {
            dispatch_int!(
                T,
                x,
                |a: P| identity(a.$usat(identity(y))),
                identity(a.$ssat(identity(y)))
            )
        }
    };
}

mixed!(
    checked_add_unsigned,
    saturating_add_unsigned,
    T::Unsigned,
    checked_add,
    checked_add_unsigned,
    saturating_add,
    saturating_add_unsigned
);

mixed!(
    checked_sub_unsigned,
    saturating_sub_unsigned,
    T::Unsigned,
    checked_sub,
    checked_sub_unsigned,
    saturating_sub,
    saturating_sub_unsigned
);

mixed!(
    checked_add_signed,
    saturating_add_signed,
    T::Signed,
    checked_add_signed,
    checked_add,
    saturating_add_signed,
    saturating_add
);

mixed!(
    checked_sub_signed,
    saturating_sub_signed,
    T::Signed,
    checked_sub_signed,
    checked_sub,
    saturating_sub_signed,
    saturating_sub
);

#[track_caller]
#[inline]
pub(crate) const fn div<T: Scalar>(x: T, y: T) -> T {
    dispatch!(T, x, |a: P| identity(a / identity::<_, P>(y)))
}

#[track_caller]
#[inline]
pub(crate) const fn rem<T: Scalar>(x: T, y: T) -> T {
    dispatch!(T, x, |a: P| identity(a % identity::<_, P>(y)))
}

#[track_caller]
#[inline]
pub(crate) const fn neg<T: SignedScalar>(x: T) -> T {
    dispatch!(
        T,
        x,
        |a: P| {
            let _ = a;
            unreachable!()
        },
        identity(a.checked_neg().expect("integer overflow")),
        identity(-a)
    )
}

#[inline]
pub(crate) const fn to_f32<T: Scalar>(x: T) -> f32 {
    dispatch!(T, x, |a: P| a as f32)
}

#[inline]
pub(crate) const fn to_f64<T: Scalar>(x: T) -> f64 {
    dispatch!(T, x, |a: P| a as f64)
}

#[inline]
pub(crate) const fn float<T: Float>(x: f64) -> T {
    match T::ID {
        <f32 as seal::Primitive>::ID => identity(x as f32),
        <f64 as seal::Primitive>::ID => identity(x),
        _ => unreachable!(),
    }
}

#[inline]
pub(crate) const fn float_midpoint<T: Float>(x: T, y: T) -> T {
    match T::ID {
        <f32 as seal::Primitive>::ID => identity(identity::<_, f32>(x).midpoint(identity(y))),
        <f64 as seal::Primitive>::ID => identity(identity::<_, f64>(x).midpoint(identity(y))),
        _ => unreachable!(),
    }
}

#[inline]
pub(crate) const fn float_abs<T: Float>(x: T) -> T {
    match T::ID {
        <f32 as seal::Primitive>::ID => identity(identity::<_, f32>(x).abs()),
        <f64 as seal::Primitive>::ID => identity(identity::<_, f64>(x).abs()),
        _ => unreachable!(),
    }
}

#[inline]
pub(crate) const fn total_cmp<T: Float>(x: T, y: T) -> Ordering {
    macro_rules! compare {
        ($left:expr, $right:expr,) => {{
            let a = $left;
            let b = $right;

            if a < b {
                Ordering::Less
            } else if a > b {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        }};
    }

    macro_rules! ordered {
        ($x:expr,$i:ty) => {{
            let bits = $x.to_bits() as $i;
            if bits < 0 { bits ^ <$i>::MAX } else { bits }
        }};
    }

    match T::ID {
        <f32 as seal::Primitive>::ID => compare!(
            ordered!(identity::<_, f32>(x), i32),
            ordered!(identity::<_, f32>(y), i32),
        ),
        <f64 as seal::Primitive>::ID => compare!(
            ordered!(identity::<_, f64>(x), i64),
            ordered!(identity::<_, f64>(y), i64),
        ),
        _ => unreachable!(),
    }
}

/// The low bit of the XOR identifies exact half ties. The arithmetic shift
/// computes the floor without forming the possibly overflowing sum.
#[inline]
pub(crate) const fn midpoint<T: Int>(x: T, y: T, mode: Rounding) -> T {
    dispatch_int!(T, x, |a: P| {
        let b: P = identity(y);
        let xor = a ^ b;
        let floor = (a & b).wrapping_add(xor >> 1);

        if xor & 1 == 0 {
            return identity(floor);
        }

        // For a negative half tie, the truncated value is floor + 1.
        let negative = const { is_signed::<T>() } && floor >> (P::BITS - 1) != 0;

        let sign = if negative {
            Sign::Negative
        } else {
            Sign::Positive
        };

        let odd = (floor & 1 != 0) ^ negative;
        let up = mode.increment(sign, Ordering::Equal, odd) ^ negative;
        identity(floor.wrapping_add(up as P))
    })
}

pub(crate) enum Remainder {
    Floor,
    TowardZero,
}

#[inline]
pub(crate) const fn remainder<T: Int>(x: T, d: T, mode: Remainder) -> Option<T> {
    dispatch_int!(
        T,
        x,
        |a: P| {
            let divisor: P = identity(d);

            if divisor == 0 {
                None
            } else {
                Some(identity(a % divisor))
            }
        },
        {
            let divisor: P = identity(d);

            if divisor == 0 {
                return None;
            }

            // MIN / -1 overflows, but the mathematical remainder is zero.
            if divisor == -1 {
                return Some(T::ZERO);
            }

            let rest = a % divisor;
            let adjust = matches!(mode, Remainder::Floor) && rest != 0 && (rest ^ divisor) < 0;

            Some(identity(if adjust {
                rest.wrapping_add(divisor)
            } else {
                rest
            }))
        }
    )
}

/// The caller proves the product fits. Truncation of an oversized factor
/// is therefore possible only when multiplying zero.
#[inline]
pub(crate) const fn mul_factor<S: Int>(x: S, factor: u128) -> S {
    dispatch_int!(S, x, |a: P| identity(a.wrapping_mul(factor as P)))
}
