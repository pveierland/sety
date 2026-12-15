use super::{
    Error, Int, Quantity, Rate, Rounding, Scalar, Unit,
    convert::{self, Projection},
    scalar,
    unit::{Multiply, Per, SameDimension},
};

impl<N: Unit, D: Unit, T: Scalar> Rate<N, D, T> {
    /// Construct a rate from the amount per denominator unit.
    #[inline]
    pub const fn from_amount_per_one(amount: Quantity<N, T>) -> Self {
        Self::new(amount.raw())
    }

    /// Return the amount for exactly one denominator unit.
    #[inline]
    pub const fn amount_per_one(self) -> Quantity<N, T> {
        Quantity::new(self.0)
    }
}

impl<N: Unit, D: Unit, T: Int> Rate<N, D, T> {
    /// Multiply by the count, returning `None` if the amount is out of range.
    #[must_use]
    #[inline]
    pub const fn checked_apply<S: Int>(self, count: Quantity<D, S>) -> Option<Quantity<N, T>> {
        match scalar::apply(self.0, count.0) {
            Ok(v) => Some(Quantity::new(v)),
            Err(_) => None,
        }
    }

    /// Multiply by the count and clamp to the amount range.
    #[inline]
    pub const fn saturating_apply<S: Int>(self, count: Quantity<D, S>) -> Quantity<N, T> {
        Quantity::new(scalar::saturating_apply(self.0, count.0))
    }

    /// Round the count for this amount. A zero rate or a count outside `S`
    /// returns `None`.
    #[must_use]
    #[inline]
    pub const fn checked_inverse<S: Int>(
        self,
        amount: Quantity<N, T>,
        mode: Rounding,
    ) -> Option<Quantity<D, S>> {
        match scalar::quotient(amount.0, self.0, Some(mode)) {
            Ok(x) => Some(Quantity::new(x)),
            Err(_) => None,
        }
    }

    /// Decompose into a floor quotient and a remainder with the rate's sign.
    /// Returns `None` for a zero rate or a quotient outside the range of `S`.
    #[must_use]
    #[inline]
    pub const fn checked_inverse_split<S: Int>(
        self,
        amount: Quantity<N, T>,
    ) -> Option<(Quantity<D, S>, Quantity<N, T>)> {
        match scalar::inverse_split(amount.0, self.0) {
            Some((count, remainder)) => Some((Quantity::new(count), Quantity::new(remainder))),
            None => None,
        }
    }

    /// Find the exact count in V. A zero rate takes precedence over an inexact
    /// result, which in turn takes precedence over overflow.
    #[inline]
    pub const fn try_inverse_to<V: Unit, S: Int>(
        self,
        amount: Quantity<N, T>,
    ) -> Result<Quantity<V, S>, Error>
    where
        D: SameDimension<V>,
    {
        self.inverse_in(amount, None)
    }

    /// Round the exact count once on the grid of V before checking the range of
    /// S. A zero rate returns [Error::ZeroDivisor].
    #[inline]
    pub const fn try_round_inverse_to<V: Unit, S: Int>(
        self,
        amount: Quantity<N, T>,
        mode: Rounding,
    ) -> Result<Quantity<V, S>, Error>
    where
        D: SameDimension<V>,
    {
        self.inverse_in(amount, Some(mode))
    }

    #[inline]
    const fn inverse_in<V: Unit, S: Int>(
        self,
        amount: Quantity<N, T>,
        mode: Option<Rounding>,
    ) -> Result<Quantity<V, S>, Error>
    where
        D: SameDimension<V>,
    {
        if scalar::is_zero(self.0) {
            return Err(Error::ZeroDivisor);
        }

        if scalar::is_zero(amount.0) {
            return Ok(Quantity::new(S::ZERO));
        }

        let Some(scale) = (const { Projection::relative::<D, V>().pair() }) else {
            return Err(Error::ScaleTooWide);
        };

        match scalar::inverse(amount.0, self.0, scale.mul, scale.div, mode) {
            Ok(value) => Ok(Quantity::new(value)),
            Err(error) => Err(error),
        }
    }
}

impl<A: Unit, B: Unit, T: Int> Rate<A, B, T> {
    /// Convert an amount per basis tick exactly after cancelling both unit
    /// changes.
    #[inline]
    pub const fn try_rescale<C: Unit, D: SameDimension<B>, S: Int>(
        self,
    ) -> Result<Rate<C, D, S>, Error>
    where
        A: SameDimension<C>,
        Per<A, C>: Multiply<Per<D, B>>,
    {
        match convert::exact::<(A, B, C, D), T, S>(self.raw()) {
            Ok(value) => Ok(Rate::new(value)),
            Err(e) => Err(e),
        }
    }

    /// Apply one rounding decision in the final grid.
    #[inline]
    pub const fn try_round_rescale<C: Unit, D: SameDimension<B>, S: Int>(
        self,
        mode: Rounding,
    ) -> Result<Rate<C, D, S>, Error>
    where
        A: SameDimension<C>,
        Per<A, C>: Multiply<Per<D, B>>,
    {
        match convert::round::<(A, B, C, D), T, S>(self.raw(), mode) {
            Ok(value) => Ok(Rate::new(value)),
            Err(e) => Err(e),
        }
    }
}
