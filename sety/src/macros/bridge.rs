//! Stable const conversion dispatch. Rate widths use casts while
//! coordinates and intervals use their full grid conversions.
use crate::{
    CoreSpan, Error, Frame, Int, Position, Quantity, Rate, Unit, WidensTo,
    convert::*,
    unit::{IntegralMultipleOf, SameDimension},
    value::Value,
};

// Tie the inherent source bridge to the representation used by the public
// relation. Inline the identity so no witness call remains in debug builds.
#[doc(hidden)]
#[inline(always)]
pub const fn require_exact<S: ExactInto<D>, D: Value>(
    _: &S,
    core: S::Core,
) -> ExactSource<S::Core> {
    ExactSource(core)
}

#[doc(hidden)]
#[inline(always)]
pub const fn require_wide<S: WideningInto<D>, D: Value>(
    _: &S,
    core: S::Core,
) -> ExactSource<S::Core> {
    ExactSource(core)
}

#[doc(hidden)]
#[inline(always)]
pub const fn require_round<S: RoundInto<D>, D: Value>(_: &S, core: S::Core) -> S::Core {
    core
}

#[doc(hidden)]
#[inline(always)]
pub const fn require_grid<S: SpanGridInto<D>, D: Value>(_: &S, core: S::Core) -> S::Core {
    core
}

#[doc(hidden)]
#[inline(always)]
pub const fn require_approx<S: ApproxInto<D>, D: Value>(_: &S, core: S::Core) -> S::Core {
    core
}

#[doc(hidden)]
pub struct ExactSource<C>(C);

macro_rules! grid {
    ($kind:ident $(,$frame:ident)?) => {
        impl<$($frame: Frame<Base = U::Base>,)? U:Unit, T:Int> ExactSource<$kind<$($frame,)? U,T>> {
            #[inline(always)]
            #[doc(hidden)]
            pub const fn try_to<V:Unit, S:Int>(self) -> Result<$kind<$($frame,)? V,S>,Error>
            where U: SameDimension<V> {
                self.0.try_to()
            }

            #[inline(always)]
            #[doc(hidden)]
            pub const fn to<V:Unit, S:Int>(self) -> $kind<$($frame,)? V,S>
            where U: IntegralMultipleOf<V>, T: WidensTo<S> {
                self.0.to()
            }
        }
    };
}

grid!(Quantity);
grid!(Position, F);
grid!(CoreSpan, F);

impl<A: Unit, B: Unit, T: Int> ExactSource<Rate<A, B, T>> {
    #[inline(always)]
    #[doc(hidden)]
    pub const fn try_to<S: Int>(self) -> Result<Rate<A, B, S>, Error> {
        self.0.try_cast()
    }

    #[inline(always)]
    #[doc(hidden)]
    pub const fn to<S: Int>(self) -> Rate<A, B, S>
    where
        T: WidensTo<S>,
    {
        self.0.cast()
    }
}

/// Bridge a primitive spelling to the identical scalar selected by an alias.
#[inline(always)]
pub const fn same_quantity<U: Unit, T: crate::Scalar, S: crate::Scalar>(
    x: Quantity<U, T>,
) -> Quantity<U, S> {
    Quantity::new(crate::core::scalar::identity(x.raw()))
}
