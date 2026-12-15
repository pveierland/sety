use ::core::ops::{Range, RangeFrom, RangeFull, RangeTo};

use crate::{
    CoreSpan, ElementUnit, Frame, Int, Position, Unit, UnsignedInt, core::seal::Integer, value,
    value::IntPosition,
};

// Keep the two outputs closed while allowing applications to define their own
// selectors.
mod selector {
    pub trait Raw {}
    impl Raw for usize {}
    impl Raw for ::core::ops::Range<usize> {}
}

/// A checked selector returning offsets relative to the visible domain.
pub trait SliceKey<I: crate::value::IntPosition> {
    /// `usize` for a single entry or `Range<usize>` for a subslice.
    type Raw: selector::Raw;

    /// Reject inverted domains and requests outside `domain`. The result
    /// is relative to `domain.start` and checked again against the slice.
    #[must_use]
    fn resolve(self, domain: ::core::ops::Range<usize>) -> Option<Self::Raw>;

    // A selector may be consumed by resolution and need not implement Debug.
    // Built-in selectors retain their coordinates for a more precise panic.
    #[doc(hidden)]
    #[must_use]
    #[track_caller]
    #[inline]
    fn __sety_index(self, domain: Range<usize>) -> Self::Raw
    where
        Self: Sized,
    {
        match self.resolve(domain.clone()) {
            Some(raw) => raw,
            None => invalid_selector(domain),
        }
    }
}

#[cold]
#[track_caller]
pub(super) fn invalid_selector(domain: Range<usize>) -> ! {
    panic!("selection outside view {domain:?}")
}

#[cold]
#[track_caller]
fn outside(key: &dyn ::core::fmt::Debug, domain: Range<usize>) -> ! {
    panic!("index {key:?} outside view {domain:?}")
}

macro_rules! checked_index {
    ($key:ident => $coordinates:expr) => {
        #[track_caller]
        #[inline]
        fn __sety_index(self, domain: Range<usize>) -> Self::Raw {
            match self.clone().resolve(domain.clone()) {
                Some(raw) => raw,
                None => {
                    let $key = self;
                    outside(&$coordinates, domain)
                }
            }
        }
    };
}

#[inline]
fn relative(d: Range<usize>, r: Range<usize>) -> Option<Range<usize>> {
    if d.start <= r.start && r.start <= r.end && r.end <= d.end {
        Some(r.start - d.start..r.end - d.start)
    } else {
        None
    }
}

impl<I: IntPosition> SliceKey<I> for I {
    type Raw = usize;

    checked_index!(i => i.raw());

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<usize> {
        let x = self.raw().host()?;

        if d.start <= x && x < d.end {
            Some(x - d.start)
        } else {
            None
        }
    }
}

macro_rules! finite_and_open {
    ($range:ident,$from:ident) => {
impl<I: IntPosition> SliceKey<I> for $range<I> {
    type Raw = Range<usize>;

    checked_index!(r => r.start.raw()..r.end.raw());

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<Self::Raw> {
        relative(d, self.start.raw().host()?..self.end.raw().host()?)
    }
}

impl<I: IntPosition> SliceKey<I> for $from<I> {
    type Raw = Range<usize>;

    checked_index!(r => r.start.raw()..);

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<Self::Raw> {
        let a = self.start.raw().host()?;
        let b = d.end;
        relative(d, a..b)
    }
}


    };
}

use ::core::range::{Range as CopyRange, RangeFrom as CopyRangeFrom};
finite_and_open!(Range, RangeFrom);
finite_and_open!(CopyRange, CopyRangeFrom);

impl<I: IntPosition> SliceKey<I> for RangeTo<I> {
    type Raw = Range<usize>;

    checked_index!(r => ..r.end.raw());

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<Self::Raw> {
        let a = d.start;
        relative(d, a..self.end.raw().host()?)
    }
}

impl<I: IntPosition> SliceKey<I> for RangeFull {
    type Raw = Range<usize>;

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<Self::Raw> {
        relative(d.clone(), d)
    }
}

// The generated impl for H knows the exact P before projection.
#[doc(hidden)]
#[inline]
pub fn span_key<H: value::Span>(h: H, d: Range<usize>) -> Option<Range<usize>> {
    let h = h.into_core();
    relative(d, h.start().raw().host()?..h.end().raw().host()?)
}

impl<I: IntPosition> SliceKey<I> for crate::Span<I> {
    type Raw = Range<usize>;

    checked_index!(h => h.raw_range());

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<Self::Raw> {
        span_key(self, d)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, S: Int> SliceKey<Position<F, U, S>> for CoreSpan<F, U, S> {
    type Raw = Range<usize>;

    checked_index!(h => h.start().raw()..h.end().raw());

    #[inline]
    fn resolve(self, d: Range<usize>) -> Option<Self::Raw> {
        span_key(self, d)
    }
}

#[doc(hidden)]
#[track_caller]
#[inline]
pub fn native_point<
    T: 'static,
    I: IntPosition<Unit: ElementUnit<Element = T>, Scalar: UnsignedInt>,
>(
    i: I,
) -> usize {
    i.raw().host().expect("index exceeds usize")
}

#[doc(hidden)]
#[track_caller]
#[inline]
pub fn native_span<T: 'static, H: value::Span>(h: H) -> Range<usize>
where
    H::Position: IntPosition<Unit: ElementUnit<Element = T>, Scalar: UnsignedInt>,
{
    native_bounds(h)
}

#[track_caller]
#[inline]
fn native_bounds<H: value::Span>(h: H) -> Range<usize> {
    let h = h.into_core();
    let start = h.start().raw().host().expect("span start exceeds usize");
    let end = h.end().raw().host().expect("span end exceeds usize");
    start..end
}
