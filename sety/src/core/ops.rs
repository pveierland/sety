//! Checked arithmetic on measurements and displacements.
pub use super::composition::{checked_compose, try_add_common};
use ::core::{
    cmp::Ordering,
    hash::{Hash, Hasher},
    iter::Sum,
    ops::*,
};

use super::{
    CoreSpan, Error, Frame, Int, Position, Quantity, Rate, Rounding, Scalar, SignedInt,
    SignedScalar, Terms, Unit, scalar,
};

macro_rules! checked_linear {
    ([$($c:tt)*] $ty:ty; $($markers:tt)*) => {
        $($c)* impl<$($markers)* T: Int> CheckedAdd<Quantity<U, T>> for $ty {
            type Output = Self;
            #[inline]
            fn checked_add(self, rhs: Quantity<U, T>) -> Option<Self> {
                self.checked_add(rhs)
            }
        }
        $($c)* impl<$($markers)* T: Int> CheckedSub<Quantity<U, T>> for $ty {
            type Output = Self;
            #[inline]
            fn checked_sub(self, rhs: Quantity<U, T>) -> Option<Self> {
                self.checked_sub(rhs)
            }
        }
    }
}

macro_rules! checked {
    ([$($c:tt)*] [$($b:tt)*]) => {
        /// Fallible addition with an independently selected output type.
        pub $($c)* trait CheckedAdd<Rhs = Self> {
            /// The result type of this operation.
            type Output;
            /// Return the sum if it is representable.
            #[must_use]
            fn checked_add(self, rhs: Rhs) -> Option<Self::Output>;
        }
        /// Fallible subtraction with an independently selected output type.
        pub $($c)* trait CheckedSub<Rhs = Self> {
            /// The result type of this operation.
            type Output;
            /// Return the difference if it is representable.
            #[must_use]
            fn checked_sub(self, rhs: Rhs) -> Option<Self::Output>;
        }
        /// Fallible multiplication with an independently selected output type.
        pub $($c)* trait CheckedMul<Rhs = Self> {
            /// The result type of this operation.
            type Output;
            /// Return the product if it is representable.
            #[must_use]
            fn checked_mul(self, rhs: Rhs) -> Option<Self::Output>;
        }
        checked_linear!([$($c)*] Quantity<U,T>;U:Unit,);
        checked_linear!([$($c)*] Position<F,U,T>;F:Frame,U:Unit<Base=F::Base>,);
        checked_linear!([$($c)*] CoreSpan<F,U,T>;F:Frame,U:Unit<Base=F::Base>,);
        $($c)* impl<U: Unit, T: Int> CheckedMul<T> for Quantity<U, T> {
            type Output = Self;
            #[inline]
            fn checked_mul(self, rhs: T) -> Option<Self> {
                self.checked_mul(rhs)
            }
        }
        $($c)* impl<N: Unit, D: Unit, T: Int, S: Int> CheckedMul<Quantity<D, S>> for Rate<N, D, T> {
            type Output = Quantity<N, T>;
            #[inline]
            fn checked_mul(self, rhs: Quantity<D, S>) -> Option<Self::Output> {
                self.checked_apply(rhs)
            }
        }
    }
}

super::conditional::conditional!(checked);

macro_rules! common {
    ($ty:ty; $($markers:tt)*) => {
        impl<$($markers)* T: Scalar> Default for $ty {
            #[inline]
            fn default() -> Self {
                Self::new(T::ZERO)
            }
        }
        impl<$($markers)* T: Scalar> PartialEq for $ty {
            #[inline]
            fn eq(&self, rhs: &Self) -> bool {
                self.0 == rhs.0
            }
        }
        impl<$($markers)* T: Scalar> PartialOrd for $ty {
            #[inline]
            fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
                self.0.partial_cmp(&rhs.0)
            }
        }
        impl<$($markers)* T: Int> Eq for $ty {}
        impl<$($markers)* T: Int> Ord for $ty {
            #[inline]
            fn cmp(&self, rhs: &Self) -> Ordering {
                self.0.cmp(&rhs.0)
            }
        }
        impl<$($markers)* T: Int> Hash for $ty {
            #[inline]
            fn hash<H: Hasher>(&self, h: &mut H) {
                self.0.hash(h)
            }
        }
        impl<$($markers)* T: Scalar> $ty {
            /// Return the smaller value, ignoring a single NaN.
            #[inline]
            pub const fn min(self, rhs: Self) -> Self {
                Self::new(scalar::min(self.0, rhs.0))
            }
            /// Return the larger value, ignoring a single NaN.
            #[inline]
            pub const fn max(self, rhs: Self) -> Self {
                Self::new(scalar::max(self.0, rhs.0))
            }
        }
        impl<$($markers)* T: Int> $ty {
            /// The smallest representable value.
            pub const MIN: Self = Self::new(T::MIN);
            /// The largest representable value.
            pub const MAX: Self = Self::new(T::MAX);
            /// Compare the stored integers in a constant expression.
            #[must_use]
            #[inline]
            pub const fn const_cmp(self, rhs: Self) -> Ordering {
                scalar::cmp(self.0, rhs.0)
            }
            /// Clamp to the inclusive bounds, returning `None` if they are reversed.
            #[must_use]
            #[inline]
            pub const fn checked_clamp(self, lo: Self, hi: Self) -> Option<Self> {
                if matches!(lo.const_cmp(hi), Ordering::Greater) {
                    None
                } else {
                    Some(self.max(lo).min(hi))
                }
            }
        }
    };
}

common!(Quantity<U,T>;U:Unit,);
common!(Position<F,U,T>;F:Frame,U:Unit<Base=F::Base>,);
common!(Rate<N,D,T>;N:Unit,D:Unit,);

macro_rules! amount {
    ($ty:ty; $($markers:tt)*) => {
        impl<$($markers)* T: Scalar> $ty {
            /// Zero in the declared units.
            pub const ZERO: Self = Self::new(T::ZERO);
            /// One in the declared units.
            pub const ONE: Self = Self::new(T::ONE);
            /// Test whether the stored value equals zero.
            #[must_use]
            #[inline]
            pub const fn is_zero(self) -> bool {
                scalar::is_zero(self.0)
            }
        }
        impl<$($markers)* T: SignedInt> $ty {
            /// Test whether the stored integer is negative.
            #[must_use]
            #[inline]
            pub const fn is_negative(self) -> bool {
                matches!(self.const_cmp(Self::ZERO), Ordering::Less)
            }
            /// Negate, returning `None` for the most negative integer.
            #[must_use]
            #[inline]
            pub const fn checked_neg(self) -> Option<Self> {
                match scalar::checked_sub(T::ZERO, self.0) {
                    Some(x) => Some(Self::new(x)),
                    None => None,
                }
            }
            /// Return the magnitude if it fits in the signed storage type.
            #[must_use]
            #[inline]
            pub const fn checked_abs(self) -> Option<Self> {
                if self.is_negative() {
                    self.checked_neg()
                } else {
                    Some(self)
                }
            }
        }
    }
}

amount!(Quantity<U,T>;U:Unit,);
amount!(Rate<N,D,T>;N:Unit,D:Unit,);

macro_rules! translate {
    ($checked:ident,$sat:ident,$scalar:ty) => {
        /// Apply the displacement, returning `None` on overflow.
        #[must_use]
        #[inline(always)]
        pub const fn $checked(self, d: Quantity<U, $scalar>) -> Option<Self> {
            match scalar::$checked(self.0, d.0) {
                Some(x) => Some(Self::new(x)),
                None => None,
            }
        }

        /// Apply the displacement, clamping to the representable bounds.
        #[inline]
        pub const fn $sat(self, d: Quantity<U, $scalar>) -> Self {
            Self::new(scalar::$sat(self.0, d.0))
        }
    };
}

macro_rules! linear {
    ($ty:ty; $($markers:tt)*) => {
        impl<$($markers)* T: Scalar> $ty {
            /// Return the absolute distance between two values.
            #[inline]
            pub const fn abs_diff(self, other: Self) -> Quantity<U, T::Magnitude> {
                Quantity::new(scalar::abs_diff(self.0, other.0))
            }
        }
        impl<$($markers)* T: Int> $ty {
            translate!(checked_add, saturating_add, T);
            translate!(checked_sub, saturating_sub, T);
            translate!(checked_add_unsigned, saturating_add_unsigned, T::Unsigned);
            translate!(checked_sub_unsigned, saturating_sub_unsigned, T::Unsigned);
            translate!(checked_add_signed, saturating_add_signed, T::Signed);
            translate!(checked_sub_signed, saturating_sub_signed, T::Signed);

            /// Round the exact midpoint without overflowing the intermediate sum.
            #[inline]
            pub const fn midpoint(self, rhs: Self, mode: Rounding) -> Self {
                Self::new(scalar::midpoint(self.0, rhs.0, mode))
            }
            /// Round the grid index before rescaling by the positive step.
            #[must_use]
            #[inline]
            pub const fn checked_align(
                self,
                step: Quantity<U, T>,
                mode: Rounding,
            ) -> Option<Self> {
                if !matches!(step.const_cmp(Quantity::ZERO), Ordering::Greater) {
                    return None;
                }
                match scalar::divide(self.0, step.0, mode) {
                    Some(index) => match scalar::checked_mul(index, step.0) {
                        Some(v) => Some(Self::new(v)),
                        None => None,
                    },
                    None => None,
                }
            }
        }
        impl<$($markers)* T: Scalar> Add<Quantity<U, T>> for $ty {
            type Output = Self;
            #[track_caller]
            #[inline]
            fn add(self, rhs: Quantity<U, T>) -> Self {
                Self::new(scalar::add(self.0, rhs.0))
            }
        }
        impl<$($markers)* T: Scalar> AddAssign<Quantity<U, T>> for $ty {
            #[track_caller]
            #[inline]
            fn add_assign(&mut self, rhs: Quantity<U, T>) {
                *self = *self + rhs
            }
        }
        impl<$($markers)* T: SignedScalar> Sub<Quantity<U, T>> for $ty {
            type Output = Self;
            #[track_caller]
            #[inline]
            fn sub(self, rhs: Quantity<U, T>) -> Self {
                Self::new(scalar::sub(self.0, rhs.0))
            }
        }
        impl<$($markers)* T: SignedScalar> SubAssign<Quantity<U, T>> for $ty {
            #[track_caller]
            #[inline]
            fn sub_assign(&mut self, rhs: Quantity<U, T>) {
                *self = *self - rhs
            }
        }
    }
}

linear!(Quantity<U,T>;U:Unit,);
linear!(Position<F,U,T>;F:Frame,U:Unit<Base=F::Base>,);

impl<F: Frame, U: Unit<Base = F::Base>, T: Scalar> Position<F, U, T> {
    /// The coordinate at zero in this frame.
    pub const ORIGIN: Self = Self::new(T::ZERO);

    /// Test whether the coordinate is zero.
    #[must_use]
    #[inline]
    pub const fn is_origin(self) -> bool {
        scalar::is_zero(self.0)
    }

    /// Return the displacement from the origin.
    #[inline]
    pub const fn offset(self) -> Quantity<U, T> {
        Quantity::new(self.0)
    }

    /// Construct a coordinate from its displacement from the origin.
    #[inline]
    pub const fn from_offset(offset: Quantity<U, T>) -> Self {
        Self::new(offset.0)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Position<F, U, T> {
    /// Convert a positive, one-based ordinal to a zero-based coordinate.
    #[inline]
    pub const fn try_from_ordinal(n: T) -> Result<Self, Error> {
        if !matches!(scalar::cmp(n, T::ZERO), Ordering::Greater) {
            return Err(Error::InvalidOrdinal);
        }

        Ok(Self::new(scalar::sub(n, T::ONE)))
    }

    /// Return the one-based ordinal, rejecting negative coordinates and
    /// overflow.
    #[inline]
    pub const fn try_ordinal(self) -> Result<T, Error> {
        if matches!(self.const_cmp(Self::ORIGIN), Ordering::Less) {
            return Err(Error::InvalidOrdinal);
        }

        match scalar::checked_add(self.0, T::ONE) {
            Some(x) => Ok(x),
            None => Err(Error::Overflow),
        }
    }

    /// Subtract the origin if the displacement fits in this scalar.
    #[must_use]
    #[inline]
    pub const fn checked_offset_from(self, origin: Self) -> Option<Quantity<U, T>> {
        self.offset().checked_sub(origin.offset())
    }

    /// Subtract the origin, clamping the displacement to the scalar range.
    #[inline]
    pub const fn saturating_offset_from(self, origin: Self) -> Quantity<U, T> {
        self.offset().saturating_sub(origin.offset())
    }

    /// Return the displacement if it fits in the corresponding signed scalar.
    #[must_use]
    #[inline]
    pub const fn checked_signed_offset_from(self, origin: Self) -> Option<Quantity<U, T::Signed>> {
        self.offset().checked_signed_diff(origin.offset())
    }

    /// Return the unsigned distance, or `None` if the start is later.
    #[must_use]
    #[inline]
    pub const fn checked_distance_from(self, start: Self) -> Option<Quantity<U, T::Unsigned>> {
        if matches!(self.const_cmp(start), Ordering::Less) {
            None
        } else {
            Some(self.abs_diff(start))
        }
    }

    /// Return the unsigned distance, or zero if the start is later.
    #[inline]
    pub const fn saturating_distance_from(self, start: Self) -> Quantity<U, T::Unsigned> {
        match self.checked_distance_from(start) {
            Some(x) => x,
            None => Quantity::ZERO,
        }
    }

    /// Test whether the offset from the origin is a multiple of the step.
    #[must_use]
    #[inline]
    pub const fn is_aligned(self, step: Quantity<U, T>) -> bool {
        self.offset().is_multiple_of(step)
    }
}

impl<U: Unit, T: SignedInt> Quantity<U, T> {
    /// Return the magnitude, including that of the most negative value.
    #[inline]
    pub const fn unsigned_abs(self) -> Quantity<U, T::Unsigned> {
        self.abs_diff(Self::ZERO)
    }
}

impl<U: Unit, T: Int> Quantity<U, T> {
    /// Subtract and return the difference if it fits in the signed counterpart.
    #[must_use]
    #[inline]
    pub const fn checked_signed_diff(self, rhs: Self) -> Option<Quantity<U, T::Signed>> {
        let magnitude = self.abs_diff(rhs).0;

        let d = if matches!(self.const_cmp(rhs), Ordering::Less) {
            scalar::checked_sub_unsigned::<T::Signed>(T::Signed::ZERO, magnitude)
        } else {
            scalar::checked_add_unsigned::<T::Signed>(T::Signed::ZERO, magnitude)
        };

        match d {
            Some(x) => Some(Quantity::new(x)),
            None => None,
        }
    }

    /// Return the product if it is representable.
    #[must_use]
    #[inline]
    pub const fn checked_mul(self, k: T) -> Option<Self> {
        match scalar::checked_mul(self.0, k) {
            Some(v) => Some(Self::new(v)),
            None => None,
        }
    }

    /// Multiply by a scalar, clamping at the representable bounds.
    #[inline]
    pub const fn saturating_mul(self, k: T) -> Self {
        Self::new(scalar::saturating_mul(self.0, k))
    }

    /// Divide and round once, rejecting a zero divisor or overflow.
    #[must_use]
    #[inline]
    pub const fn checked_div(self, k: T, mode: Rounding) -> Option<Self> {
        match scalar::divide(self.0, k, mode) {
            Some(v) => Some(Self::new(v)),
            None => None,
        }
    }

    /// Return the rounded number of divisor units, rejecting zero divisors and
    /// overflow.
    #[must_use]
    #[inline]
    pub const fn checked_count(self, d: Self, mode: Rounding) -> Option<T> {
        scalar::divide(self.0, d.0, mode)
    }

    /// Return the remainder of floor division, with the sign of the divisor.
    #[must_use]
    #[inline]
    pub const fn checked_rem_floor(self, d: Self) -> Option<Self> {
        match scalar::remainder(self.0, d.0, scalar::Remainder::Floor) {
            Some(v) => Some(Self::new(v)),
            None => None,
        }
    }

    /// Return the remainder of truncating division, with the sign of the
    /// dividend.
    #[must_use]
    #[inline]
    pub const fn checked_rem_toward_zero(self, d: Self) -> Option<Self> {
        match scalar::remainder(self.0, d.0, scalar::Remainder::TowardZero) {
            Some(v) => Some(Self::new(v)),
            None => None,
        }
    }

    /// Multiply by a fraction, rounding once before checking the result.
    #[must_use]
    #[inline]
    pub const fn checked_scale(self, factor: Terms<T>, mode: Rounding) -> Option<Self> {
        match scalar::ratio(self.0, factor.numerator(), factor.denominator(), mode) {
            Some(v) => Some(Self::new(v)),
            None => None,
        }
    }

    /// Scale by a ratio of like quantities without rounding intermediate
    /// products.
    #[must_use]
    #[inline]
    pub const fn checked_proportion<D: Unit, S: Int>(
        self,
        fraction: Terms<Quantity<D, S>>,
        mode: Rounding,
    ) -> Option<Self> {
        match scalar::ratio(
            self.0,
            fraction.numerator().0,
            fraction.denominator().0,
            mode,
        ) {
            Some(v) => Some(Self::new(v)),
            None => None,
        }
    }

    /// Test divisibility, treating zero as a multiple of every step including
    /// zero.
    #[must_use]
    #[inline]
    pub const fn is_multiple_of(self, step: Self) -> bool {
        match self.checked_rem_toward_zero(step) {
            Some(r) => r.is_zero(),
            None => self.is_zero(),
        }
    }

    /// Add in iteration order, stopping at the first overflow.
    #[must_use]
    #[inline]
    pub fn checked_sum(iter: impl IntoIterator<Item = Self>) -> Option<Self> {
        iter.into_iter().try_fold(Self::ZERO, Self::checked_add)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: SignedScalar> Sub for Position<F, U, T> {
    type Output = Quantity<U, T>;

    #[track_caller]
    #[inline]
    fn sub(self, rhs: Self) -> Self::Output {
        self.offset() - rhs.offset()
    }
}

impl<U: Unit, T: SignedScalar> Neg for Quantity<U, T> {
    type Output = Self;

    #[track_caller]
    #[inline]
    fn neg(self) -> Self {
        Self::new(scalar::neg(self.0))
    }
}

impl<U: Unit, T: Scalar> Div for Quantity<U, T> {
    type Output = T;

    #[track_caller]
    #[inline]
    fn div(self, rhs: Self) -> T {
        scalar::div(self.0, rhs.0)
    }
}

macro_rules! scaling {
    ($trait:ident,$op:ident,$assign:ident,$update:ident,$rhs:ty,$arg:ident,$v:expr) => {
        impl<U: Unit, T: Scalar> $trait<$rhs> for Quantity<U, T> {
            type Output = Self;

            #[track_caller]
            #[inline]
            fn $op(self, $arg: $rhs) -> Self {
                Self::new(scalar::$op(self.0, $v))
            }
        }

        impl<U: Unit, T: Scalar> $assign<$rhs> for Quantity<U, T> {
            #[track_caller]
            #[inline]
            fn $update(&mut self, rhs: $rhs) {
                *self = $trait::$op(*self, rhs)
            }
        }
    };
}

scaling!(Mul, mul, MulAssign, mul_assign, T, rhs, rhs);
scaling!(Div, div, DivAssign, div_assign, T, rhs, rhs);
scaling!(Rem, rem, RemAssign, rem_assign, Self, rhs, rhs.0);

macro_rules! primitive_left {
    ($($t:ty),*) => {$(
        impl<U: Unit> Mul<Quantity<U, $t>> for $t {
            type Output = Quantity<U, $t>;
            #[track_caller]
            #[inline]
            fn mul(self, rhs: Self::Output) -> Self::Output {
                rhs * self
            }
        }
    )*}
}

primitive_left!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64
);

impl<U: Unit, T: Scalar> Sum for Quantity<U, T> {
    #[track_caller]
    #[inline]
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        let mut total = Self::ZERO;

        for item in iter {
            total += item;
        }

        total
    }
}

impl<'a, U: Unit, T: Scalar> Sum<&'a Self> for Quantity<U, T> {
    #[track_caller]
    #[inline]
    fn sum<I: Iterator<Item = &'a Self>>(iter: I) -> Self {
        Self::sum(iter.copied())
    }
}
