//! Half-open ranges preserve direction until converted into a span.
use ::core::{ops::Range, range::Range as CopyRange};

use super::{
    CoreSpan, Error, Frame, Int, Position, Quantity, Span, Unit, span,
    value::{self, IntPosition},
};

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Position<F, U, T> {
    /// Return the range if the exclusive endpoint fits.
    #[inline]
    #[must_use]
    pub const fn checked_range(self, length: Quantity<U, T::Unsigned>) -> Option<Range<Self>> {
        match self.checked_add_unsigned(length) {
            Some(end) => Some(self..end),
            None => None,
        }
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> CoreSpan<F, U, T> {
    #[inline]
    #[must_use]
    /// Returns the half-open bounds as positions.
    pub const fn position_range(self) -> Range<Position<F, U, T>> {
        self.start()..self.end()
    }

    #[inline]
    #[must_use]
    /// Returns the original scalar bounds without changing widths.
    pub const fn raw_range(self) -> Range<T> {
        self.start().raw()..self.end().raw()
    }

    /// Check containment before subtracting in the full displacement width.
    /// Absolute endpoints need not fit the host.
    #[inline]
    #[must_use]
    pub fn relative_range(
        self,
        child: impl value::Span<Position = Position<F, U, T>>,
    ) -> Option<Range<usize>> {
        let child = child.into_core();

        if !self.contains_span(child) {
            return None;
        }

        let offset = |p: Position<F, U, T>| p.abs_diff(self.start()).try_to_usize().ok();
        Some(offset(child.start())?..offset(child.end())?)
    }
}

/// Operations shared by the two finite, half-open standard range types.
pub trait RangeExt<P: IntPosition> {
    /// A reversed range has no length. An empty range has length zero.
    #[must_use]
    fn checked_len(&self) -> Option<crate::value::ExtentOf<P>>;

    /// Checks endpoint order and forms a typed span.
    fn try_span(&self) -> Result<Span<P>, Error>;

    /// Checks order and converts both endpoints to host indices.
    fn try_to_usize_range(&self) -> Result<::core::ops::Range<usize>, Error>;

    /// Checks order and iterates through the included positions.
    fn try_positions(&self) -> Result<span::Iter<P>, Error>;

    /// Preserve the input endpoints, including their order.
    #[must_use]
    fn raw_range(&self) -> ::core::ops::Range<P::Scalar>;

    #[must_use]
    /// Returns a contained child's offsets from this range's start, if they
    /// fit.
    fn relative_range(
        &self,
        child: impl Into<::core::ops::Range<P>>,
    ) -> Option<::core::ops::Range<usize>>;
}

macro_rules! ranges {
    ($range:ident) => {
        impl<P: IntPosition> RangeExt<P> for $range<P> {
            #[inline]
            fn checked_len(&self) -> Option<crate::value::ExtentOf<P>> {
                self.try_span().ok().map(Span::len)
            }

            #[inline]
            fn try_span(&self) -> Result<Span<P>, Error> {
                Span::try_new(self.start..self.end)
            }

            #[inline]
            fn try_to_usize_range(&self) -> Result<Range<usize>, Error> {
                self.try_span()?.try_to_usize_range()
            }

            #[inline]
            fn try_positions(&self) -> Result<span::Iter<P>, Error> {
                Ok(span::Iter::new(self.try_span()?))
            }

            #[inline]
            fn relative_range(&self, child: impl Into<Range<P>>) -> Option<Range<usize>> {
                let parent = self.try_span().ok()?;
                parent.relative_range(child.into().try_span().ok()?)
            }

            #[inline]
            fn raw_range(&self) -> Range<P::Scalar> {
                self.start.into_core().raw()..self.end.into_core().raw()
            }
        }

        impl<P: IntPosition> TryFrom<$range<P>> for Span<P> {
            type Error = Error;

            #[inline]
            fn try_from(r: $range<P>) -> Result<Self, Error> {
                r.try_span()
            }
        }

        impl<P: IntPosition> From<Span<P>> for $range<P> {
            #[inline]
            fn from(h: Span<P>) -> Self {
                h.position_range().into()
            }
        }

        impl<F: Frame, U: Unit<Base = F::Base>, T: Int> TryFrom<$range<Position<F, U, T>>>
            for CoreSpan<F, U, T>
        {
            type Error = Error;

            #[inline]
            fn try_from(r: $range<Position<F, U, T>>) -> Result<Self, Error> {
                Self::try_new(r.into())
            }
        }

        impl<F: Frame, U: Unit<Base = F::Base>, T: Int> From<CoreSpan<F, U, T>>
            for $range<Position<F, U, T>>
        {
            #[inline]
            fn from(h: CoreSpan<F, U, T>) -> Self {
                h.position_range().into()
            }
        }
    };
}

ranges!(Range);
ranges!(CopyRange);
