//! Typed spans retain the endpoint identity while all geometry stays in
//! CoreSpan.
use ::core::{
    cmp::Ordering,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    ops::Range,
};

use super::{
    super::{
        CoreSpan, CoreSpanOf, Difference, Error, WidensTo,
        ops::{CheckedAdd, CheckedSub},
        value::{self, ExtentOf, IntPosition, SignedDeltaOf, Value},
    },
    Chunks, Iter,
};

/// An ordered half-open interval in the exact coordinate type `P`.
///
/// With `zerocopy-0_8`, a span can expose its native bytes. Decode the
/// endpoints separately and use [`try_new`](Self::try_new) to enforce ordering.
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
pub struct Span<P: IntPosition>(CoreSpanOf<P>, PhantomData<fn(P) -> P>);

impl<P: IntPosition> value::Span for Span<P> {
    type Position = P;
}

impl<P: IntPosition> Copy for Span<P> {}

impl<P: IntPosition> Clone for Span<P> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<P: IntPosition> Default for Span<P> {
    #[inline]
    fn default() -> Self {
        Self::from_core(CoreSpan::default())
    }
}

impl<P: IntPosition> PartialEq for Span<P> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}

impl<P: IntPosition> Eq for Span<P> {}

impl<P: IntPosition> PartialOrd for Span<P> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<P: IntPosition> Ord for Span<P> {
    #[inline]
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl<P: IntPosition> Hash for Span<P> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state)
    }
}

impl<P: IntPosition> fmt::Display for Span<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl<P: IntPosition> fmt::Debug for Span<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Span<")?;
        P::__sety_fmt_position(f)?;
        write!(f, ">({:?}..{:?})", self.0.start().raw(), self.0.end().raw())
    }
}

impl<P: IntPosition> IntoIterator for Span<P> {
    type IntoIter = Iter<P>;
    type Item = P;

    #[inline]
    fn into_iter(self) -> Iter<P> {
        self.iter()
    }
}

impl<P: IntPosition> Span<P> {
    #[inline(always)]
    /// Removes the endpoint role while retaining its frame, tick and width.
    pub const fn into_core(self) -> CoreSpanOf<P> {
        self.0
    }

    #[inline(always)]
    /// Restores the endpoint role of an already ordered core span.
    pub const fn from_core(x: CoreSpanOf<P>) -> Self {
        Self(x, PhantomData)
    }

    #[must_use]
    #[inline]
    /// Returns the bounds as original scalar values.
    pub const fn raw_range(self) -> Range<P::Scalar> {
        self.0.raw_range()
    }

    #[must_use]
    #[inline]
    /// Returns both endpoints as lossless host indices.
    pub const fn to_usize_range(self) -> Range<usize>
    where
        P::Scalar: WidensTo<usize>,
    {
        self.0.to_usize_range()
    }

    #[inline]
    /// Converts both endpoints to host indices, checking representability.
    pub const fn try_to_usize_range(self) -> Result<Range<usize>, Error> {
        self.0.try_to_usize_range()
    }

    #[must_use]
    #[inline]
    /// Tests whether the start equals the exclusive end.
    pub const fn is_empty(self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    #[inline]
    /// Compares starts first and then exclusive ends.
    pub const fn const_cmp(self, other: Self) -> Ordering {
        self.0.const_cmp(other.0)
    }

    #[must_use]
    #[inline]
    /// Returns the common interval, including an empty interval for touching
    /// bounds.
    pub const fn intersection(self, other: Self) -> Option<Self> {
        Self::wrap(self.0.intersection(other.0))
    }

    #[inline]
    /// Returns the smallest interval enclosing both spans.
    pub const fn hull(self, other: Self) -> Self {
        Self::from_core(self.0.hull(other.0))
    }

    #[must_use]
    #[inline]
    /// Returns the hull when the spans overlap or touch.
    pub const fn merge(self, other: Self) -> Option<Self> {
        Self::wrap(self.0.merge(other.0))
    }

    #[inline]
    /// Returns the pieces left after removing the other span.
    pub const fn difference(self, other: Self) -> Difference<Self> {
        match self.0.difference(other.0) {
            Difference::Empty => Difference::Empty,
            Difference::One(a) => Difference::One(Self::from_core(a)),
            Difference::Two(a, b) => Difference::Two(Self::from_core(a), Self::from_core(b)),
        }
    }

    #[must_use]
    #[inline]
    /// Returns the contained child's offsets from the start when both fit.
    pub fn relative_range(self, child: impl value::Span<Position = P>) -> Option<Range<usize>> {
        self.0.relative_range(child.into_core())
    }

    #[inline]
    /// Visits the included positions in order.
    pub fn iter(self) -> Iter<P> {
        Iter::new(self)
    }

    #[must_use]
    #[inline]
    /// Partitions the span by a positive length. A zero length gives `None`.
    pub fn checked_chunks(self, n: ExtentOf<P>) -> Option<Chunks<Self>> {
        Chunks::new(self, n)
    }

    #[inline(always)]
    const fn wrap(x: Option<CoreSpanOf<P>>) -> Option<Self> {
        match x {
            Some(v) => Some(Self::from_core(v)),
            None => None,
        }
    }

    #[inline(always)]
    const fn result(x: Result<CoreSpanOf<P>, Error>) -> Result<Self, Error> {
        match x {
            Ok(v) => Ok(Self::from_core(v)),
            Err(e) => Err(e),
        }
    }

    #[inline(always)]
    const fn parts(x: Option<(CoreSpanOf<P>, CoreSpanOf<P>)>) -> Option<(Self, Self)> {
        match x {
            Some((a, b)) => Some((Self::from_core(a), Self::from_core(b))),
            None => None,
        }
    }
}

macro_rules! translate {
    (@one [$($c:tt)*] [$($b:tt)*] $arg:ty; $name:ident) => {
        impl<P: IntPosition> Span<P> {
                #[must_use]
                #[inline]
                /// Translates both endpoints together if both results are representable.
                pub $($c)* fn $name(self, x:$arg) -> Option<Self> where $arg: $($b)* Value {
                    Self::wrap(self.0.$name(x.into_core()))
                }
        }
    };
    ($c:tt $b:tt $arg:ty; $($name:ident),*) => {
        $(translate!(@one $c $b $arg; $name);)*
    };
}

macro_rules! bridges {
    ([$($c:tt)*] [$($b:tt)*]) => {
        $($c)* impl<P: IntPosition> Value for Span<P> {
            type Core = CoreSpanOf<P>;
            #[inline(always)]
            fn into_core(self) -> Self::Core { self.into_core() }
            #[inline(always)]
            fn from_core(x: Self::Core) -> Self { Self::from_core(x) }
        }

        impl<P: IntPosition> Span<P> {
            #[inline]
            /// Checks half-open bounds, rejecting an end before the start.
            pub $($c)* fn try_new(bounds: Range<P>) -> Result<Self,Error> where P: $($b)* Value {
                Self::result(CoreSpan::try_new(bounds.start.into_core()..bounds.end.into_core()))
            }

            #[inline]
            /// Constructs a cursor at a position.
            pub $($c)* fn empty_at(p:P) -> Self where P: $($b)* Value {
                Self::from_core(CoreSpan::empty_at(p.into_core()))
            }

            #[inline]
            /// Constructs the span if adding the length produces a representable end.
            pub $($c)* fn try_from_start_len(a:P,n:ExtentOf<P>) -> Result<Self,Error>
            where P: $($b)* Value, ExtentOf<P>: $($b)* Value {
                Self::result(CoreSpan::try_from_start_len(a.into_core(),n.into_core()))
            }

            #[must_use]
            #[inline]
            /// Returns the inclusive start.
            pub $($c)* fn start(self) -> P where P: $($b)* Value { P::from_core(self.0.start()) }

            #[must_use]
            #[inline]
            /// Returns the exclusive end.
            pub $($c)* fn end(self) -> P where P: $($b)* Value { P::from_core(self.0.end()) }

            #[must_use]
            #[inline]
            /// Returns both bounds in their nominal role.
            pub $($c)* fn position_range(self) -> Range<P> where P: $($b)* Value {
                self.start()..self.end()
            }

            #[must_use]
            #[inline]
            /// Returns the unsigned distance between the endpoints.
            pub $($c)* fn len(self) -> ExtentOf<P> where ExtentOf<P>: $($b)* Value {
                ExtentOf::<P>::from_core(self.0.len())
            }

            #[must_use]
            #[inline]
            /// Returns the start if the span contains a position.
            pub $($c)* fn first(self) -> Option<P> where P: $($b)* Value {
                match self.0.first() {Some(p)=>Some(P::from_core(p)),None=>None}
            }

            #[must_use]
            #[inline]
            /// Returns the last included position, or `None` for an empty span.
            pub $($c)* fn last(self) -> Option<P> where P: $($b)* Value {
                match self.0.last() {Some(p)=>Some(P::from_core(p)),None=>None}
            }

            #[must_use]
            #[inline]
            /// Tests membership with an inclusive start and exclusive end.
            pub $($c)* fn contains(self, p:P) -> bool where P: $($b)* Value {
                self.0.contains(p.into_core())
            }

            #[must_use]
            #[inline]
            #[cfg_attr(
                not(sety_nightly),
                expect(clippy::implied_bounds_in_impls, reason = "Nightly needs the const Value bound")
            )]
            /// Tests enclosure, including empty cursors at either endpoint.
            pub $($c)* fn contains_span(self, other:impl value::Span<Position=P> + $($b)* Value) -> bool {
                self.0.contains_span(other.into_core())
            }

            #[must_use]
            #[inline]
            #[cfg_attr(
                not(sety_nightly),
                expect(clippy::implied_bounds_in_impls, reason = "Nightly needs the const Value bound")
            )]
            /// Tests whether both spans contain at least one shared position.
            pub $($c)* fn overlaps(self, other:impl value::Span<Position=P> + $($b)* Value) -> bool {
                self.0.overlaps(other.into_core())
            }

            #[must_use]
            #[inline]
            /// Splits at any boundary from the start through the exclusive end.
            pub $($c)* fn split_at(self, p:P) -> Option<(Self,Self)> where P: $($b)* Value {
                Self::parts(self.0.split_at(p.into_core()))
            }

            #[must_use]
            #[inline]
            /// Splits at an unsigned distance from the start.
            pub $($c)* fn split_at_offset(self, n:ExtentOf<P>) -> Option<(Self,Self)>
            where ExtentOf<P>: $($b)* Value {
                Self::parts(self.0.split_at_offset(n.into_core()))
            }
        }

        translate!([$($c)*] [$($b)*] P::Delta; checked_add, checked_sub, checked_align_inner, checked_align_outer);
        translate!([$($c)*] [$($b)*] SignedDeltaOf<P>; checked_add_signed, checked_sub_signed);
        translate!([$($c)*] [$($b)*] ExtentOf<P>; checked_add_unsigned, checked_sub_unsigned);

        $($c)* impl<P: IntPosition> CheckedAdd<P::Delta> for Span<P> where P::Delta: $($b)* Value {
            type Output = Self;
            #[inline]
            fn checked_add(self, x:P::Delta) -> Option<Self> { self.checked_add(x) }
        }
        $($c)* impl<P: IntPosition> CheckedSub<P::Delta> for Span<P> where P::Delta: $($b)* Value {
            type Output = Self;
            #[inline]
            fn checked_sub(self, x:P::Delta) -> Option<Self> { self.checked_sub(x) }
        }
    };
}

super::super::conditional::conditional!(bridges);
