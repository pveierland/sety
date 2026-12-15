use super::{super::*, scale::Projection};

impl<F: Frame<Base = U::Base>, U: Unit, T: Int> CoreSpan<F, U, T> {
    /// Widen both endpoints, preserving the location of empty spans.
    #[inline]
    pub const fn cast<S: Int>(self) -> CoreSpan<F, U, S>
    where
        T: WidensTo<S>,
    {
        CoreSpan([self.start().cast(), self.end().cast()])
    }

    /// Change storage only when both endpoints fit.
    #[inline]
    pub const fn try_cast<S: Int>(self) -> Result<CoreSpan<F, U, S>, Error> {
        pair(self.start().try_cast(), self.end().try_cast())
    }

    /// Convert both endpoints exactly, rejecting fractional coordinates and
    /// overflow.
    #[inline]
    pub const fn try_to<V: Unit, S: Int>(self) -> Result<CoreSpan<F, V, S>, Error>
    where
        U: SameDimension<V>,
    {
        pair(self.start().try_to(), self.end().try_to())
    }

    /// Convert both endpoints after proving the entire source range fits.
    #[inline]
    pub const fn to<V: Unit, S: Int>(self) -> CoreSpan<F, V, S>
    where
        U: IntegralMultipleOf<V>,
        T: WidensTo<S>,
    {
        CoreSpan([self.start().to(), self.end().to()])
    }

    /// Subtract the anchor from both endpoints to change frames.
    #[inline]
    pub const fn try_relative_to<G: Frame<Base = F::Base>>(
        self,
        anchor: Position<F, U, T>,
    ) -> Result<CoreSpan<G, U, T>, Error> {
        pair(
            self.start().try_relative_to(anchor),
            self.end().try_relative_to(anchor),
        )
    }

    /// Add the anchor to both endpoints to change frames.
    #[inline]
    pub const fn try_anchored_at<G: Frame<Base = F::Base>>(
        self,
        anchor: Position<G, U, T>,
    ) -> Result<CoreSpan<G, U, T>, Error> {
        pair(
            self.start().try_anchored_at(anchor),
            self.end().try_anchored_at(anchor),
        )
    }

    /// Cover the interval on the new grid. Empty cursors round down.
    #[inline]
    pub const fn try_outer_to<V: Unit, S: Int>(self) -> Result<CoreSpan<F, V, S>, Error>
    where
        U: SameDimension<V>,
    {
        if const { Projection::relative::<U, V>().pair().is_none() }
            && (!scalar::is_zero(self.start().raw()) || !scalar::is_zero(self.end().raw()))
        {
            return Err(Error::ScaleTooWide);
        }

        let end = if self.is_empty() {
            Rounding::Floor
        } else {
            Rounding::Ceil
        };

        pair(
            self.start().try_round_to(Rounding::Floor),
            self.end().try_round_to(end),
        )
    }

    /// Find the largest contained span, rejecting intervals with no grid point.
    #[inline]
    pub const fn try_inner_to<V: Unit, S: Int>(self) -> Result<CoreSpan<F, V, S>, Error>
    where
        U: SameDimension<V>,
    {
        let Some(k) = (const { Projection::relative::<U, V>().pair() }) else {
            return if scalar::is_zero(self.start().raw()) && scalar::is_zero(self.end().raw()) {
                Ok(CoreSpan([Position::new(S::ZERO); 2]))
            } else {
                Err(Error::ScaleTooWide)
            };
        };

        if k.div == 1 {
            return self.try_to();
        }

        let start = super::scale::rounded_parts::<(U, V), T, S>(self.start().raw(), Rounding::Ceil);

        // Check containment before reporting endpoint overflow. If the length
        // exceeds u128::MAX, even one unit per tick covers the distance to
        // the next grid point, which is strictly less than k.div.
        if start.remainder != 0
            && let Ok(n) = scalar::cast::<_, u128>(self.len().raw())
            && n.saturating_mul(k.mul) < k.div - start.remainder
        {
            return Err(Error::NoGridPoint);
        }

        let first = match start.value {
            Ok(x) => Position::new(x),
            Err(e) => return Err(e),
        };

        match self.end().try_round_to(Rounding::Floor) {
            Ok(end) => Ok(CoreSpan([first, end])),
            Err(e) => Err(e),
        }
    }
}

// Both endpoints undergo the same monotone transformation, or have
// already passed the inner-grid feasibility check.
#[inline]
const fn pair<F: Frame<Base = U::Base>, U: Unit, T: Int>(
    a: Result<Position<F, U, T>, Error>,
    b: Result<Position<F, U, T>, Error>,
) -> Result<CoreSpan<F, U, T>, Error> {
    match (a, b) {
        (Ok(a), Ok(b)) => Ok(CoreSpan([a, b])),
        (Err(Error::Inexact), _) | (_, Err(Error::Inexact)) => Err(Error::Inexact),
        (Err(e), _) | (_, Err(e)) => Err(e),
    }
}
