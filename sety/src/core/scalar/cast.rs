use super::{primitive::dispatch_int, *};
use crate::Error;

// Sign-extend signed inputs and zero-extend unsigned inputs before comparing
// to the destination limits. Share the two linear dispatches across all pairs.
#[inline(always)]
pub(super) const fn bits<T: Int>(x: T) -> u128 {
    dispatch_int!(T, x, |value: P| value as u128)
}

#[inline(always)]
const fn from_bits<T: Int>(bits: u128) -> T {
    dispatch_int!(T, T::ZERO, |_zero: P| identity(bits as P))
}

#[inline]
pub(crate) const fn cast<T: Int, S: Int>(x: T) -> Result<S, Error> {
    let value = bits(x);

    let outside = if const { is_signed::<T>() } && (value as i128) < 0 {
        (value as i128) < const { bits(S::MIN) as i128 }
    } else {
        value > const { bits(S::MAX) }
    };

    if outside {
        Err(Error::Overflow)
    } else {
        Ok(from_bits(value))
    }
}

#[inline]
pub(crate) const fn saturating_cast<T: Int, S: Int>(x: T) -> S {
    match cast(x) {
        Ok(value) => value,
        Err(_) if const { is_signed::<T>() } && (bits(x) as i128) < 0 => S::MIN,
        Err(_) => S::MAX,
    }
}

#[inline]
pub(crate) const fn widen<T: WidensTo<S>, S: Int>(x: T) -> S {
    from_bits(bits(x))
}

#[inline]
pub(crate) const fn to_usize<T: WidensTo<usize>>(x: T) -> usize {
    dispatch_int!(T, x, |value: P| value as usize)
}

#[inline]
pub(crate) const fn from_usize<T: Int>(x: usize) -> T
where
    usize: WidensTo<T>,
{
    identity(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check<T: Int, S: Int + TryFrom<T>>(values: &[T]) {
        for &value in values {
            let expected = S::try_from(value).map_err(|_| Error::Overflow);
            let clamped = expected.unwrap_or(if value < T::ZERO { S::MIN } else { S::MAX });
            assert_eq!(cast::<T, S>(value), expected);
            assert_eq!(saturating_cast::<T, S>(value), clamped);
        }
    }

    macro_rules! integer_types {
        ($visit:ident) => {
            $visit!(
                u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize
            );
        };
    }

    macro_rules! destinations {
        ($($ty:ty),*) => {
            fn destinations<T: Int>(values: &[T])
            where
                $($ty: TryFrom<T>,)*
            {
                $(check::<T, $ty>(values);)*
            }
        };
    }

    integer_types!(destinations);

    #[test]
    fn primitive_boundaries() {
        macro_rules! sources {
            ($($ty:ty),*) => {$(
                destinations::<$ty>(&[<$ty>::MIN, <$ty>::MIN + 1, 0, 1, <$ty>::MAX - 1, <$ty>::MAX]);
            )*};
        }

        integer_types!(sources);

        for shift in [7, 8, 15, 16, 31, 32, 63, 64, 127] {
            let limit = 1u128 << shift;
            destinations(&[limit - 1, limit, limit + 1]);

            if shift < 127 {
                let low = -(limit as i128);
                destinations(&[low - 1, low, low + 1]);
            }
        }
    }
}
