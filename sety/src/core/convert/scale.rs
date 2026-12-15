use super::super::*;

/// The two projections are independent. A missing denominator proves
/// inexactness for any nonzero count even if the numerator is also too big.
#[derive(Clone, Copy)]
pub(crate) struct Projection {
    pub mul: Option<u128>,
    pub div: Option<u128>,
}

pub(crate) struct Factor {
    pub mul: u128,
    pub div: u128,
}

impl Projection {
    pub(crate) const fn of<K: Unit>() -> Self {
        let (mul, div) = markers::terms::<K>();
        Self { mul, div }
    }

    pub(crate) const fn relative<U: SameDimension<V>, V: Unit>() -> Self {
        validate_inputs::<U, V>();
        Self::of::<Per<U, V>>()
    }

    pub(crate) const fn endpoints<A, B, C, D>() -> Self
    where
        A: SameDimension<C>,
        B: Unit,
        C: Unit,
        D: SameDimension<B>,
        Per<A, C>: Multiply<Per<D, B>>,
    {
        validate_inputs::<A, C>();
        validate_inputs::<D, B>();
        Self::of::<Product<Per<A, C>, Per<D, B>>>()
    }

    pub(crate) const fn reverse(self) -> Self {
        Self {
            mul: self.div,
            div: self.mul,
        }
    }

    pub(crate) const fn pair(self) -> Option<Factor> {
        match (self.mul, self.div) {
            (Some(mul), Some(div)) => Some(Factor { mul, div }),
            _ => None,
        }
    }

    pub(crate) const fn require(self) -> Factor {
        self.pair().expect("sety: relative scale exceeds u128")
    }
}

// Associate the projection with the grid, not a function argument. Rust
// can then discard unused arithmetic before codegen even at opt-level 0.
pub(crate) trait Grid {
    const SCALE: Projection;

    // Only read on the projected branch. Inline constants in unreachable
    // branches must still evaluate for grids wider than u128.
    const BOUNDED: Factor = match Self::SCALE.pair() {
        Some(pair) => pair,
        None => Factor { mul: 1, div: 1 },
    };
}

impl<U: SameDimension<V>, V: Unit> Grid for (U, V) {
    const SCALE: Projection = Projection::relative::<U, V>();
}

pub(crate) struct InverseGrid<U, V>(::core::marker::PhantomData<(U, V)>);

impl<U: SameDimension<V>, V: Unit> Grid for InverseGrid<U, V> {
    const SCALE: Projection = Projection::relative::<U, V>().reverse();
}

impl<A: SameDimension<C>, B: Unit, C: Unit, D: SameDimension<B>> Grid for (A, B, C, D)
where
    Per<A, C>: Multiply<Per<D, B>>,
{
    const SCALE: Projection = Projection::endpoints::<A, B, C, D>();
}

// For a nonzero magnitude, an unrepresentable denominator always exceeds
// the whole input. If only the multiplier is missing, check divisibility.
#[inline]
pub(crate) const fn exact<G: Grid, T: Int, S: Int>(value: T) -> Result<S, Error> {
    if const { matches!(G::SCALE.mul, Some(1)) && matches!(G::SCALE.div, Some(1)) } {
        return scalar::cast(value);
    }

    if const { G::SCALE.pair().is_some() } {
        let d = G::BOUNDED.div;

        if const { matches!(G::SCALE.mul, Some(1)) } {
            return scalar::divide_ticks(value, d, None).value;
        }

        return scalar::exact_product(value, G::BOUNDED.mul, d);
    }

    if scalar::is_zero(value) {
        return Ok(S::ZERO);
    }

    if let Some(d) = G::SCALE.div
        && scalar::magnitude(value).is_multiple_of(d)
    {
        return Err(Error::Overflow);
    }

    Err(Error::Inexact)
}

#[inline]
pub(crate) const fn round<G: Grid, T: Int, S: Int>(value: T, mode: Rounding) -> Result<S, Error> {
    if const { G::SCALE.pair().is_none() } {
        return if scalar::is_zero(value) {
            Ok(S::ZERO)
        } else if const { matches!(G::SCALE.div, Some(1)) } {
            Err(Error::Overflow)
        } else {
            Err(Error::ScaleTooWide)
        };
    }

    if const { matches!(G::SCALE.mul, Some(1)) && matches!(G::SCALE.div, Some(1)) } {
        return scalar::cast(value);
    }

    if const { G::BOUNDED.direct_shrink::<T, S>() } {
        return Ok(shrink::<G, T, S>(value, mode));
    }

    rounded_parts::<G, T, S>(value, mode).value
}

// Also retain the floor remainder for inner-grid feasibility tests.
// The caller has already checked the availability of both terms.
#[inline]
pub(super) const fn rounded_parts<G: Grid, T: Int, S: Int>(
    value: T,
    mode: Rounding,
) -> scalar::Scaled<S> {
    let d = G::BOUNDED.div;

    if const { matches!(G::SCALE.mul, Some(1)) } {
        scalar::divide_ticks(value, d, Some(mode))
    } else if const {
        T::BITS == 128
            && G::BOUNDED.div > 1
            && G::BOUNDED.mul <= u64::MAX as u128
            && G::BOUNDED.div <= u64::MAX as u128
    } {
        scalar::small_ratio(value, G::BOUNDED.mul as u64, d as u64, Some(mode))
    } else {
        scalar::scaled(value, G::BOUNDED.mul, d, Some(mode))
    }
}

#[inline(always)]
pub(crate) const fn factor<U: SameDimension<V>, V: Unit>() -> Factor {
    const { Projection::relative::<U, V>().require() }
}

struct Limits {
    negative: u128,
    positive: u128,
}

const fn limits<T: Int>() -> Limits {
    let width = if scalar::is_pointer::<T>() {
        16
    } else {
        T::BITS
    };

    if scalar::is_signed::<T>() {
        let negative = 1u128 << (width - 1);

        Limits {
            negative,
            positive: negative - 1,
        }
    } else {
        Limits {
            negative: 0,
            positive: u128::MAX >> (128 - width),
        }
    }
}

// A value-only conversion can skip the floor remainder needed by inner
// grids. The static predicate proves both scalar types are exactly u128.
#[inline(always)]
const fn shrink<G: Grid, T: Int, S: Int>(value: T, mode: Rounding) -> S {
    let f = G::BOUNDED;

    scalar::identity(scalar::shrink_odd(
        scalar::identity(value),
        f.mul,
        f.div,
        mode,
    ))
}

impl Factor {
    const fn direct_shrink<T: Int, S: Int>(&self) -> bool {
        matches!(T::TAG, scalar::Tag::U128)
            && matches!(S::TAG, scalar::Tag::U128)
            && self.mul > 1
            && self.mul < self.div
            && self.div <= u64::MAX as u128
            && self.div & 1 == 1
    }

    pub(crate) const fn check<T: Int, S: Int>(&self) {
        // Pointer sources have no fixed upper bound. In every other case
        // the tightest portable pointer bound is attained at 16 bits.
        assert!(
            !scalar::is_pointer::<T>() || scalar::is_pointer::<S>(),
            "unbounded pointer source"
        );

        let src = limits::<T>();
        let dst = limits::<S>();

        assert!(
            scalar::product_le(src.negative, self.mul, dst.negative, self.div)
                && scalar::product_le(src.positive, self.mul, dst.positive, self.div),
            "conversion exceeds destination range"
        );
    }

    pub(crate) const fn exact<T: WidensTo<S>, S: Int>(&self) {
        assert!(self.div == 1, "fractional unit conversion");
        self.check::<T, S>();
    }
}

macro_rules! scaled {
    ($kind:ident [$($f:ident,)?] $($bounds:tt)*) => {
        impl<$($bounds)*> $kind<$($f,)? U, T> {
            /// Convert exactly, rejecting fractional values and overflow.
            #[inline]
            pub const fn try_to<V: Unit, S: Int>(
                self,
            ) -> Result<$kind<$($f,)? V, S>, Error> where U: SameDimension<V> {
                match exact::<(U,V),T,S>(self.raw()) {
                    Ok(v) => Ok($kind::new(v)),
                    Err(e) => Err(e),
                }
            }
            /// Convert exactly after proving the entire source range fits at compile time.
            #[inline]
            pub const fn to<V: Unit, S: Int>(self) -> $kind<$($f,)? V, S>
            where
                T: WidensTo<S>, U: IntegralMultipleOf<V>,
            {
                let multiplier = const {
                    let factor = factor::<U, V>();
                    factor.exact::<T, S>();
                    factor.mul
                };
                let value = scalar::widen::<T, S>(self.raw());
                $kind::new(scalar::mul_factor(value, multiplier))
            }
            /// Round on the destination grid and reject out-of-range results.
            #[inline]
            pub const fn try_round_to<V: Unit, S: Int>(
                self,
                mode: Rounding,
            ) -> Result<$kind<$($f,)? V, S>, Error> where U: SameDimension<V> {
                match round::<(U,V),T,S>(self.raw(),mode) {
                    Ok(v) => Ok($kind::new(v)),
                    Err(e) => Err(e),
                }
            }
            /// Round after proving that every source value fits under every mode.
            #[inline]
            pub const fn total_round_to<V: Unit, S: Int>(
                self,
                mode: Rounding,
            ) -> $kind<$($f,)? V, S> where U: SameDimension<V> {
                const { factor::<U, V>().check::<T, S>() }
                if const { <(U, V) as Grid>::BOUNDED.direct_shrink::<T, S>() } {
                    $kind::new(shrink::<(U, V), T, S>(self.raw(), mode))
                } else {
                    unwrap(self.try_round_to(mode))
                }
            }
            /// Round in destination units and clamp to the destination range.
            #[inline]
            pub const fn saturating_round_to<V: Unit, S: Int>(
                self,
                mode: Rounding,
            ) -> $kind<$($f,)? V, S> where U: SameDimension<V> {
                const { let _ = factor::<U, V>(); }
                match self.try_round_to(mode) {
                    Ok(value) => value,
                    Err(_) => $kind::new(scalar::clamp_overflow(self.raw())),
                }
            }
            /// Split into whole destination ticks and a remainder in source units.
            #[must_use = "split returns the whole ticks and the remainder"]
            #[inline]
            pub const fn split<V: IntegralMultipleOf<U>>(self) -> ($kind<$($f,)? V, T>, Quantity<U, T>)
            where
                T: UnsignedInt,
            {
                let (x, r) = scalar::split(self.raw(), factor::<V, U>().mul)
                    .expect("unsigned remainder fits");
                ($kind::new(x), Quantity::new(r))
            }
            /// Use floor division and return `None` if the unsigned remainder does not fit.
            #[must_use]
            #[inline]
            pub const fn checked_split<V: IntegralMultipleOf<U>>(
                self,
            ) -> Option<($kind<$($f,)? V, T>, Quantity<U, T::Unsigned>)>
            where
                T: SignedInt,
            {
                match scalar::split(self.raw(), factor::<V, U>().mul) {
                    Some((x, r)) => Some(($kind::new(x), Quantity::new(r))),
                    None => None,
                }
            }
            /// Return the stored integer as a host index if it fits.
            #[inline]
            pub const fn try_to_usize(self) -> Result<usize, Error> {
                scalar::cast(self.raw())
            }
            /// Wrap a host index if it fits in the scalar.
            #[inline]
            pub const fn try_from_usize(x: usize) -> Result<Self, Error> {
                match scalar::cast(x) {
                    Ok(v) => Ok(Self::new(v)),
                    Err(e) => Err(e),
                }
            }
            /// Read the scalar as a host index using a portable widening.
            #[must_use]
            #[inline]
            pub const fn to_usize(self) -> usize
            where
                T: WidensTo<usize>,
            {
                scalar::to_usize(self.raw())
            }
            /// Wrap a host index using a portable widening.
            #[inline]
            pub const fn from_usize(x: usize) -> Self
            where
                usize: WidensTo<T>,
            {
                Self::new(scalar::from_usize(x))
            }
        }
    };
}

scaled!(Quantity [] U:Unit,T:Int);
scaled!(Position [F,] F:Frame<Base=U::Base>,U:Unit,T:Int);

macro_rules! casts {
    ($kind:ident [$($m:ident),+] $($bounds:tt)+) => {
        impl<$($bounds)+> $kind<$($m,)+ T> {
            /// Widen the stored integer without changing its semantic type.
            #[inline]
            pub const fn cast<S: Int>(self) -> $kind<$($m,)+ S> where T: WidensTo<S> {
                $kind::new(scalar::widen(self.raw()))
            }

            /// Change storage if the count fits the destination.
            #[inline]
            pub const fn try_cast<S: Int>(self) -> Result<$kind<$($m,)+ S>, Error> {
                match scalar::cast(self.raw()) {
                    Ok(x) => Ok($kind::new(x)),
                    Err(e) => Err(e),
                }
            }
            /// Change integer storage, clamping to the destination range.
            #[inline]
            pub const fn saturating_cast<S: Int>(self) -> $kind<$($m,)+ S> {
                $kind::new(scalar::saturating_cast(self.raw()))
            }
        }
    };
}

casts!(Quantity [U] U:Unit,T:Int);
casts!(Position [F,U] F:Frame,U:Unit<Base=F::Base>,T:Int);
casts!(Rate [N,D] N:Unit,D:Unit,T:Int);

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Position<F, U, T> {
    /// Subtract the anchor to express this coordinate in a new frame.
    #[inline]
    pub const fn try_relative_to<G: Frame<Base = F::Base>>(
        self,
        anchor: Self,
    ) -> Result<Position<G, U, T>, Error> {
        match scalar::checked_sub(self.raw(), anchor.raw()) {
            Some(x) => Ok(Position::new(x)),
            None => Err(Error::Overflow),
        }
    }

    /// Add the anchor to express this coordinate in the anchor’s frame.
    #[inline]
    pub const fn try_anchored_at<G: Frame<Base = F::Base>>(
        self,
        anchor: Position<G, U, T>,
    ) -> Result<Position<G, U, T>, Error> {
        match scalar::checked_add(self.raw(), anchor.raw()) {
            Some(x) => Ok(Position::new(x)),
            None => Err(Error::Overflow),
        }
    }
}
