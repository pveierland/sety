use ::core::{
    cmp::Ordering::{self, *},
    hash::{Hash, Hasher},
    ops::{Bound, Range, RangeBounds},
};

use super::super::{
    CoreSpan, Difference, Error, Frame, Int, Position, Quantity, Rounding, Unit, WidensTo, span,
};

macro_rules! translate {
    ($method:ident,$delta:ty) => {
        /// Translates both endpoints, returning `None` if either overflows.
        #[must_use]
        #[inline]
        pub const fn $method(self, delta: $delta) -> Option<Self> {
            match (self.start().$method(delta), self.end().$method(delta)) {
                (Some(a), Some(b)) => Some(Self([a, b])),
                _ => None,
            }
        }
    };
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> CoreSpan<F, U, T> {
    translate!(checked_add,Quantity<U,T>);

    translate!(checked_sub,Quantity<U,T>);

    translate!(checked_add_signed,Quantity<U,T::Signed>);

    translate!(checked_sub_signed,Quantity<U,T::Signed>);

    translate!(checked_add_unsigned,Quantity<U,T::Unsigned>);

    translate!(checked_sub_unsigned,Quantity<U,T::Unsigned>);

    /// Returns this core span unchanged.
    #[inline]
    pub const fn into_core(self) -> Self {
        self
    }

    /// Returns the supplied core span unchanged.
    #[inline]
    pub const fn from_core(x: Self) -> Self {
        x
    }

    /// Constructs a half-open span, rejecting reversed endpoints.
    #[inline]
    pub const fn try_new(bounds: Range<Position<F, U, T>>) -> Result<Self, Error> {
        if matches!(bounds.start.const_cmp(bounds.end), Greater) {
            Err(Error::Reversed)
        } else {
            Ok(Self([bounds.start, bounds.end]))
        }
    }

    /// Constructs the empty span at `p`.
    #[inline]
    pub const fn empty_at(p: Position<F, U, T>) -> Self {
        Self([p, p])
    }

    /// Adds an unsigned extent to the start, checking the exclusive end.
    #[inline]
    pub const fn try_from_start_len(
        a: Position<F, U, T>,
        n: Quantity<U, T::Unsigned>,
    ) -> Result<Self, Error> {
        match a.checked_add_unsigned(n) {
            Some(b) => Ok(Self([a, b])),
            None => Err(Error::Overflow),
        }
    }

    /// Returns the inclusive lower boundary, including for an empty span.
    #[inline]
    pub const fn start(self) -> Position<F, U, T> {
        self.0[0]
    }

    /// Returns the exclusive upper boundary.
    #[inline]
    pub const fn end(self) -> Position<F, U, T> {
        self.0[1]
    }

    /// Returns the unsigned distance from start to end.
    #[inline]
    pub const fn len(self) -> Quantity<U, T::Unsigned> {
        self.end().abs_diff(self.start())
    }

    /// Returns whether the two boundaries coincide.
    #[must_use]
    #[inline]
    pub const fn is_empty(self) -> bool {
        matches!(self.start().const_cmp(self.end()), Equal)
    }

    /// Compares the starts, breaking ties by the exclusive ends.
    #[must_use]
    #[inline]
    pub const fn const_cmp(self, other: Self) -> Ordering {
        match self.start().const_cmp(other.start()) {
            Equal => self.end().const_cmp(other.end()),
            order => order,
        }
    }

    /// Returns the first included position, or `None` for an empty span.
    #[must_use]
    #[inline]
    pub const fn first(self) -> Option<Position<F, U, T>> {
        if self.is_empty() {
            None
        } else {
            Some(self.start())
        }
    }

    /// Returns the last included position, or `None` for an empty span.
    #[must_use]
    #[inline]
    pub const fn last(self) -> Option<Position<F, U, T>> {
        if self.is_empty() {
            None
        } else {
            self.end().checked_sub(Quantity::ONE)
        }
    }

    /// Tests membership, excluding the upper boundary.
    #[must_use]
    #[inline]
    pub const fn contains(self, p: Position<F, U, T>) -> bool {
        !matches!(p.const_cmp(self.start()), Less) && matches!(p.const_cmp(self.end()), Less)
    }

    /// Tests whether both boundaries of `x` lie within these boundaries.
    /// An empty span at either boundary is contained.
    #[must_use]
    #[inline]
    pub const fn contains_span(self, x: Self) -> bool {
        !matches!(x.start().const_cmp(self.start()), Less)
            && !matches!(x.end().const_cmp(self.end()), Greater)
    }

    /// Returns whether the two spans share at least one position.
    #[must_use]
    #[inline]
    pub const fn overlaps(self, x: Self) -> bool {
        matches!(
            self.start()
                .max(x.start())
                .const_cmp(self.end().min(x.end())),
            Less
        )
    }

    /// Returns the common interval. Touching spans yield an empty cursor.
    #[must_use]
    #[inline]
    pub const fn intersection(self, x: Self) -> Option<Self> {
        match Self::try_new(self.start().max(x.start())..self.end().min(x.end())) {
            Ok(h) => Some(h),
            Err(_) => None,
        }
    }

    /// Returns the smallest span enclosing both pairs of boundaries.
    #[inline]
    pub const fn hull(self, x: Self) -> Self {
        Self([self.start().min(x.start()), self.end().max(x.end())])
    }

    /// Returns the hull if the spans overlap or touch.
    #[must_use]
    #[inline]
    pub const fn merge(self, x: Self) -> Option<Self> {
        if self.intersection(x).is_some() {
            Some(self.hull(x))
        } else {
            None
        }
    }

    /// Splits at a boundary from the start through the exclusive end.
    #[must_use]
    #[inline]
    pub const fn split_at(self, p: Position<F, U, T>) -> Option<(Self, Self)> {
        if self.contains_span(Self::empty_at(p)) {
            Some((Self([self.start(), p]), Self([p, self.end()])))
        } else {
            None
        }
    }

    /// Splits at a distance from the start, rejecting distances past the end.
    #[must_use]
    #[inline]
    pub const fn split_at_offset(self, n: Quantity<U, T::Unsigned>) -> Option<(Self, Self)> {
        match self.start().checked_add_unsigned(n) {
            Some(p) => self.split_at(p),
            None => None,
        }
    }

    /// Returns the nonempty intervals left after removing `x`, in order.
    pub const fn difference(self, x: Self) -> Difference<Self> {
        if self.is_empty() {
            return Difference::Empty;
        }

        if !self.overlaps(x) {
            return Difference::One(self);
        }

        let left = matches!(self.start().const_cmp(x.start()), Less);
        let right = matches!(self.end().const_cmp(x.end()), Greater);

        match (left, right) {
            (true, true) => {
                Difference::Two(Self([self.start(), x.start()]), Self([x.end(), self.end()]))
            }
            (true, false) => Difference::One(Self([self.start(), x.start()])),
            (false, true) => Difference::One(Self([x.end(), self.end()])),
            _ => Difference::Empty,
        }
    }

    /// Rounds the start up and the end down to multiples of a positive step.
    /// Returns `None` for crossed bounds, invalid steps or overflow.
    #[must_use]
    #[inline]
    pub const fn checked_align_inner(self, step: Quantity<U, T>) -> Option<Self> {
        match (
            self.start().checked_align(step, Rounding::Ceil),
            self.end().checked_align(step, Rounding::Floor),
        ) {
            (Some(a), Some(b)) if !matches!(a.const_cmp(b), Greater) => Some(Self([a, b])),
            _ => None,
        }
    }

    /// Rounds outward to multiples of a positive step, checking for overflow.
    /// An empty span stays empty at the rounded-down position.
    #[must_use]
    #[inline]
    pub const fn checked_align_outer(self, step: Quantity<U, T>) -> Option<Self> {
        let Some(a) = self.start().checked_align(step, Rounding::Floor) else {
            return None;
        };

        if self.is_empty() {
            return Some(Self::empty_at(a));
        }

        match self.end().checked_align(step, Rounding::Ceil) {
            Some(b) => Some(Self([a, b])),
            None => None,
        }
    }

    /// Converts both endpoints to host indices without checking slice bounds.
    #[must_use]
    #[inline]
    pub const fn to_usize_range(self) -> Range<usize>
    where
        T: WidensTo<usize>,
    {
        self.start().to_usize()..self.end().to_usize()
    }

    /// Converts both endpoints to host indices, rejecting negative or oversized
    /// values.
    #[inline]
    pub const fn try_to_usize_range(self) -> Result<Range<usize>, Error> {
        match (self.start().try_to_usize(), self.end().try_to_usize()) {
            (Ok(a), Ok(b)) => Ok(a..b),
            _ => Err(Error::Overflow),
        }
    }

    /// Visits each included position in ascending order.
    #[inline]
    pub fn iter(self) -> span::Iter<Position<F, U, T>> {
        span::Iter::new(self)
    }

    /// Partitions from the start into chunks of length `n`, rejecting zero.
    /// The last chunk may be shorter.
    #[must_use]
    #[inline]
    pub fn checked_chunks(self, n: Quantity<U, T::Unsigned>) -> Option<span::Chunks<Self>> {
        span::Chunks::new(self, n)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> IntoIterator for CoreSpan<F, U, T> {
    type IntoIter = span::Iter<Self::Item>;
    type Item = Position<F, U, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> RangeBounds<Position<F, U, T>>
    for CoreSpan<F, U, T>
{
    #[inline]
    fn start_bound(&self) -> Bound<&Position<F, U, T>> {
        Bound::Included(&self.0[0])
    }

    #[inline]
    fn end_bound(&self) -> Bound<&Position<F, U, T>> {
        Bound::Excluded(&self.0[1])
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Default for CoreSpan<F, U, T> {
    #[inline]
    fn default() -> Self {
        Self::empty_at(Position::ORIGIN)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> PartialEq for CoreSpan<F, U, T> {
    #[inline]
    fn eq(&self, rhs: &Self) -> bool {
        self.0 == rhs.0
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Eq for CoreSpan<F, U, T> {}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> PartialOrd for CoreSpan<F, U, T> {
    #[inline]
    fn partial_cmp(&self, rhs: &Self) -> Option<Ordering> {
        Some(self.cmp(rhs))
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Ord for CoreSpan<F, U, T> {
    #[inline]
    fn cmp(&self, rhs: &Self) -> Ordering {
        self.const_cmp(*rhs)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Int> Hash for CoreSpan<F, U, T> {
    #[inline]
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.hash(h)
    }
}
