use ::core::marker::PhantomData;

use super::*;

// Both positions preserve semantic identity without inheriting marker auto
// traits.
type InvariantPair<A, B> = PhantomData<fn(A, B) -> (A, B)>;

/// A scalar measurement in unit `U`, also used as a displacement.
///
/// Add quantities of the same type or multiply and divide by a scalar.
/// Subtraction requires a signed scalar. For unsigned inputs use
/// [`checked_sub`](Self::checked_sub) to detect a shortfall or
/// [`abs_diff`](Self::abs_diff) for the unsigned distance in either direction.
///
/// With `zerocopy-0_8`, the scalar determines the native byte layout and
/// alignment. Convert endianness explicitly when writing a wire format.
#[must_use]
#[repr(transparent)]
#[cfg_attr(
    feature = "zerocopy-0_8",
    derive(
        ::zerocopy::KnownLayout,
        ::zerocopy::Immutable,
        ::zerocopy::IntoBytes,
        ::zerocopy::Unaligned,
        ::zerocopy::FromBytes
    )
)]
pub struct Quantity<U: Unit, T: Scalar>(pub(super) T, PhantomData<fn(U) -> U>);

/// A coordinate in frame `F` measured from its origin in unit `U`.
///
/// With `zerocopy-0_8`, native bytes carry only the scalar. The reader
/// supplies the frame and unit.
///
/// Add a quantity to advance. Signed positions support subtraction by a
/// quantity or another position. For unsigned positions use
/// [`checked_sub`](Self::checked_sub) to retreat, or
/// [`checked_offset_from`](Self::checked_offset_from) for a displacement.
/// [`checked_distance_from`](Self::checked_distance_from) rejects a later
/// start, [`saturating_distance_from`](Self::saturating_distance_from) gives
/// zero in that case, and [`abs_diff`](Self::abs_diff) ignores direction.
#[must_use]
#[repr(transparent)]
#[cfg_attr(
    feature = "zerocopy-0_8",
    derive(
        ::zerocopy::KnownLayout,
        ::zerocopy::Immutable,
        ::zerocopy::IntoBytes,
        ::zerocopy::Unaligned,
        ::zerocopy::FromBytes
    )
)]
pub struct Position<F: Frame, U: Unit<Base = F::Base>, T: Scalar>(
    pub(super) T,
    InvariantPair<F, U>,
);

/// An ordered half-open interval. Equal endpoints preserve an empty cursor.
///
/// With `zerocopy-0_8` the endpoints can be viewed as bytes. To decode,
/// read both positions and use [`try_new`](Self::try_new) to check their order.
#[must_use]
#[repr(transparent)]
#[cfg_attr(
    feature = "zerocopy-0_8",
    derive(
        ::zerocopy::KnownLayout,
        ::zerocopy::Immutable,
        ::zerocopy::IntoBytes,
        ::zerocopy::Unaligned
    )
)]
pub struct CoreSpan<F: Frame, U: Unit<Base = F::Base>, T: Int>(pub(super) [Position<F, U, T>; 2]);

/// The amount in `AmountUnit` per one `BasisUnit`.
///
/// The `zerocopy-0_8` feature exposes the scalar in native byte order.
#[must_use]
#[repr(transparent)]
#[cfg_attr(
    feature = "zerocopy-0_8",
    derive(
        ::zerocopy::KnownLayout,
        ::zerocopy::Immutable,
        ::zerocopy::IntoBytes,
        ::zerocopy::Unaligned,
        ::zerocopy::FromBytes
    )
)]
pub struct Rate<AmountUnit: Unit, BasisUnit: Unit, T: Scalar>(
    pub(super) T,
    InvariantPair<AmountUnit, BasisUnit>,
);

/// The core span with the frame, unit and storage of position type `P`.
pub type CoreSpanOf<P> = CoreSpan<
    <P as value::Position>::Frame,
    <P as value::Affine>::Unit,
    <P as value::ScalarValue>::Scalar,
>;

// Construction and extraction are representation changes only. Inline them
// through both inherent and Value methods to avoid debug calls per operand.
macro_rules! storage {
    ($ty:ty; $($bounds:tt)*) => {
        impl<$($bounds)*> Clone for $ty { fn clone(&self) -> Self { *self } }
        impl<$($bounds)*> Copy for $ty {}
        impl<$($bounds)*> $ty {
            /// Wrap a scalar without changing its representation.
            #[inline(always)]
            pub const fn new(x: T) -> Self {
                Self(x, PhantomData)
            }
            /// Return the stored scalar without changing units.
            #[must_use]
            #[inline(always)]
            pub const fn raw(self) -> T { self.0 }
            /// Return this core value unchanged.
            #[inline(always)]
            pub const fn into_core(self) -> Self { self }
            /// Accept an already constructed core value.
            #[inline(always)]
            pub const fn from_core(x: Self) -> Self { x }
        }

    }
}

storage!(Quantity<U,T>; U: Unit, T: Scalar);
storage!(Position<F,U,T>; F: Frame, U: Unit<Base=F::Base>, T: Scalar);
storage!(Rate<N,D,T>; N: Unit, D: Unit, T: Scalar);

impl<U: Unit, T: Scalar> value::Quantity for Quantity<U, T> {
    const ONE: Self = Self::new(T::ONE);
    const ZERO: Self = Self::new(T::ZERO);
}

impl<U: Unit, T: Int> value::IntQuantity for Quantity<U, T> {
    type Extent = Quantity<U, T::Unsigned>;
    type SignedDelta = Quantity<U, T::Signed>;

    const MAX: Self = Self::new(T::MAX);
    const MIN: Self = Self::new(T::MIN);
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Scalar> value::Position for Position<F, U, T> {
    type Frame = F;

    const ORIGIN: Self = Self::new(T::ZERO);

    fn __sety_fmt_position(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        write!(
            f,
            "Position<{}, {:?}, {}>",
            ::core::any::type_name::<F>(),
            U::default(),
            ::core::any::type_name::<T>()
        )
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> value::IntPosition for Position<F, U, T> {
    const MAX: Self = Self::new(T::MAX);
    const MIN: Self = Self::new(T::MIN);
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> value::Span for CoreSpan<F, U, T> {
    type Position = Position<F, U, T>;
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Copy for CoreSpan<F, U, T> {}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Clone for CoreSpan<F, U, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<U: Unit, T: Scalar> value::Affine for Quantity<U, T> {
    type Delta = Self;
    type Unit = U;
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Scalar> value::Affine for Position<F, U, T> {
    type Delta = Quantity<U, T>;
    type Unit = U;
}

impl<N: Unit, D: Unit, T: Scalar> value::Rate for Rate<N, D, T> {
    type Amount = Quantity<N, T>;
    type Basis = Quantity<D, T>;

    const ONE: Self = Self::new(T::ONE);
    const ZERO: Self = Self::new(T::ZERO);
}

impl<N: Unit, D: Unit, T: Int> value::IntRate for Rate<N, D, T> {
    const MAX: Self = Self::new(T::MAX);
    const MIN: Self = Self::new(T::MIN);
}

macro_rules! identity {
    ([$($c:tt)*] $ty:ty; $($bounds:tt)*) => {
        $($c)* impl<$($bounds)*> value::Value for $ty {
            type Core = Self;
            #[inline(always)]
            fn into_core(self) -> Self { self }
            #[inline(always)]
            fn from_core(x: Self) -> Self { x }
        }
    };
}

macro_rules! values {
    ([$($c:tt)*] [$($b:tt)*]) => {
        identity!([$($c)*] Quantity<U,T>; U: Unit, T: Scalar);
        identity!([$($c)*] Position<F,U,T>; F: Frame, U: Unit<Base=F::Base>, T: Scalar);
        identity!([$($c)*] Rate<N,D,T>; N: Unit, D: Unit, T: Scalar);
        identity!([$($c)*] CoreSpan<F,U,T>; F: Frame, U: Unit<Base=F::Base>, T: Int);
    };
}

super::conditional::conditional!(values);
