//! Products form a new quantity. Composition preserves ordered endpoints.
use super::{
    Error, Float, Int, Quantity, Rate, Rounding, Scalar, Unit,
    convert::Projection,
    scalar,
    unit::{Common, CommonWith, Divide, Multiply, Per, Product, SameDimension},
    value::IntRate,
};

type RateProduct<A, B, C, D, T> = Quantity<Product<Per<A, B>, Per<C, D>>, T>;

impl<A: Unit, T: Int> Quantity<A, T> {
    /// Multiplies counts without converting either tick.
    #[inline]
    #[must_use]
    pub const fn checked_product<B: Unit, S: Int>(
        self,
        rhs: Quantity<B, S>,
    ) -> Option<Quantity<Product<A, B>, T>>
    where
        A: Multiply<B>,
    {
        match scalar::apply(self.raw(), rhs.raw()) {
            Ok(x) => Some(Quantity::new(x)),
            Err(_) => None,
        }
    }

    /// Divides exactly, leaving any scale in the quotient's unit.
    #[inline]
    pub const fn try_quotient<B: Unit, S: Int>(
        self,
        rhs: Quantity<B, S>,
    ) -> Result<Quantity<Per<A, B>, T>, Error>
    where
        A: Divide<B>,
    {
        self.quotient_with(rhs, None)
    }

    /// Divides counts and rounds once in the resulting tick.
    #[inline]
    pub const fn try_round_quotient<B: Unit, S: Int>(
        self,
        rhs: Quantity<B, S>,
        mode: Rounding,
    ) -> Result<Quantity<Per<A, B>, T>, Error>
    where
        A: Divide<B>,
    {
        self.quotient_with(rhs, Some(mode))
    }

    #[inline]
    const fn quotient_with<B: Unit, S: Int>(
        self,
        rhs: Quantity<B, S>,
        mode: Option<Rounding>,
    ) -> Result<Quantity<Per<A, B>, T>, Error>
    where
        A: Divide<B>,
    {
        match scalar::mixed_quotient(self.raw(), rhs.raw(), mode) {
            Ok(x) => Ok(Quantity::new(x)),
            Err(e) => Err(e),
        }
    }
}

impl<A: Divide<B>, B: Unit, T: Scalar> Rate<A, B, T> {
    /// Forgets the choice of endpoints, preserving the exact storage bits.
    #[inline]
    pub const fn into_quantity(self) -> Quantity<Per<A, B>, T> {
        Quantity::new(self.raw())
    }

    /// Selects these endpoints for an equivalent quotient.
    #[inline]
    pub const fn from_quantity(value: Quantity<Per<A, B>, T>) -> Self {
        Self::new(value.raw())
    }
}

impl<A: Unit, B: Unit, T: Int> Rate<A, B, T> {
    /// Retains all unmatched factors in the product.
    #[inline]
    #[must_use]
    pub const fn checked_product<C: Divide<D>, D: Unit, S: Int>(
        self,
        rhs: Rate<C, D, S>,
    ) -> Option<RateProduct<A, B, C, D, T>>
    where
        A: Divide<B>,
        Per<A, B>: Multiply<Per<C, D>>,
    {
        self.into_quantity().checked_product(rhs.into_quantity())
    }

    /// Applies this mapping after the supplied one, checking the output width.
    #[inline]
    #[must_use]
    pub const fn checked_compose<C: Unit, S: Int>(
        self,
        inner: Rate<B, C, S>,
    ) -> Option<Rate<A, C, T>> {
        match scalar::apply(self.raw(), inner.raw()) {
            Ok(x) => Some(Rate::new(x)),
            Err(_) => None,
        }
    }

    #[inline]
    const fn scaled<V: SameDimension<B>, S: Int>(
        self,
        rhs: S,
        mode: Option<Rounding>,
    ) -> Result<T, Error> {
        let Some(factor) = (const { Projection::relative::<V, B>().pair() }) else {
            if scalar::is_zero(self.raw()) || scalar::is_zero(rhs) {
                return Ok(T::ZERO);
            }

            return Err(Error::ScaleTooWide);
        };

        scalar::scaled_product(self.raw(), rhs, factor.mul, factor.div, mode)
    }

    /// Applies this rate to a different basis tick with no intermediate
    /// rounding.
    #[inline]
    pub const fn try_apply_from<V: SameDimension<B>, S: Int>(
        self,
        count: Quantity<V, S>,
    ) -> Result<Quantity<A, T>, Error> {
        match self.scaled::<V, S>(count.raw(), None) {
            Ok(x) => Ok(Quantity::new(x)),
            Err(e) => Err(e),
        }
    }

    /// Rounds the result after combining the count and its relative scale.
    #[inline]
    pub const fn try_round_apply_from<V: SameDimension<B>, S: Int>(
        self,
        count: Quantity<V, S>,
        mode: Rounding,
    ) -> Result<Quantity<A, T>, Error> {
        match self.scaled::<V, S>(count.raw(), Some(mode)) {
            Ok(x) => Ok(Quantity::new(x)),
            Err(e) => Err(e),
        }
    }

    /// Changes the middle tick and composes exactly.
    #[inline]
    pub const fn try_compose_from<V: SameDimension<B>, C: Unit, S: Int>(
        self,
        inner: Rate<V, C, S>,
    ) -> Result<Rate<A, C, T>, Error> {
        match self.scaled::<V, S>(inner.raw(), None) {
            Ok(x) => Ok(Rate::new(x)),
            Err(e) => Err(e),
        }
    }

    /// Changes the middle tick and rounds only the final composed rate.
    #[inline]
    pub const fn try_round_compose_from<V: SameDimension<B>, C: Unit, S: Int>(
        self,
        inner: Rate<V, C, S>,
        mode: Rounding,
    ) -> Result<Rate<A, C, T>, Error> {
        match self.scaled::<V, S>(inner.raw(), Some(mode)) {
            Ok(x) => Ok(Rate::new(x)),
            Err(e) => Err(e),
        }
    }
}

impl<A: Unit, T: Float> Quantity<A, T> {
    /// Multiplies two quantities with the same floating representation.
    #[inline]
    pub const fn product<B: Unit>(self, rhs: Quantity<B, T>) -> Quantity<Product<A, B>, T>
    where
        A: Multiply<B>,
    {
        Quantity::new(scalar::mul(self.raw(), rhs.raw()))
    }

    /// Divides with primitive floating-point semantics.
    #[inline]
    pub const fn quotient<B: Unit>(self, rhs: Quantity<B, T>) -> Quantity<Per<A, B>, T>
    where
        A: Divide<B>,
    {
        Quantity::new(scalar::div(self.raw(), rhs.raw()))
    }
}

impl<A: Unit, B: Unit, T: Float> Rate<A, B, T> {
    /// Multiplies two floating-point rates as quantities.
    #[inline]
    pub const fn product<C: Divide<D>, D: Unit>(
        self,
        rhs: Rate<C, D, T>,
    ) -> RateProduct<A, B, C, D, T>
    where
        A: Divide<B>,
        Per<A, B>: Multiply<Per<C, D>>,
    {
        self.into_quantity().product(rhs.into_quantity())
    }

    /// Applies this floating-point mapping after the supplied mapping.
    #[inline]
    pub const fn compose<C: Unit>(self, inner: Rate<B, C, T>) -> Rate<A, C, T> {
        Rate::new(scalar::mul(self.raw(), inner.raw()))
    }
}

/// Composes declared rates only when the middle quantity types agree.
#[inline]
#[must_use]
pub fn checked_compose<L, R, O>(outer: L, inner: R) -> Option<O>
where
    L: IntRate,
    R: IntRate<Amount = L::Basis>,
    O: IntRate<Amount = L::Amount, Basis = R::Basis, Scalar = L::Scalar>,
{
    outer
        .into_core()
        .checked_compose(inner.into_core())
        .map(O::from_core)
}

/// Adds counts at their greatest common tick, preserving cancellation
/// before checking the result against the destination's scalar bounds.
#[inline]
pub fn try_add_common<A: CommonWith<B>, B: Unit, T: Int>(
    x: Quantity<A, T>,
    y: Quantity<B, T>,
) -> Result<Quantity<Common<A, B>, T>, Error> {
    let ratio = const { Projection::relative::<A, B>() };

    let multiplier = |scale: Option<u128>, v: T| match scale {
        Some(n) => Ok(n),
        None if scalar::is_zero(v) => Ok(1),
        None => Err(Error::ScaleTooWide),
    };

    let m = multiplier(ratio.mul, x.raw())?;
    let n = multiplier(ratio.div, y.raw())?;
    scalar::common_sum(x.raw(), y.raw(), m, n).map(Quantity::new)
}
