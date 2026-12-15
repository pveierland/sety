use ::core::{marker::PhantomData, ops::Range};

use super::storage::point;
use crate::{UnsignedInt, value::IntPosition};

/// Absolute positions remaining in a traversal. Holds no borrow of the entries.
#[must_use]
pub struct Indices<I> {
    remaining: Range<usize>,
    key: PhantomData<fn(I) -> I>,
}

impl<I> Indices<I> {
    #[inline]
    pub(super) fn new(remaining: Range<usize>) -> Self {
        Self {
            remaining,
            key: PhantomData,
        }
    }
}

impl<I> Clone for Indices<I> {
    #[inline]
    fn clone(&self) -> Self {
        Self::new(self.remaining.clone())
    }
}

impl<I> ::core::fmt::Debug for Indices<I> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_tuple("Indices").field(&self.remaining).finish()
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>> Iterator for Indices<I> {
    type Item = I;

    #[inline]
    fn next(&mut self) -> Option<I> {
        self.remaining.next().map(point)
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<I> {
        self.remaining.nth(n).map(point)
    }

    #[inline]
    fn fold<B, F: FnMut(B, I) -> B>(self, init: B, mut f: F) -> B {
        self.remaining.fold(init, |acc, x| f(acc, point(x)))
    }

    #[inline]
    fn last(self) -> Option<I> {
        self.remaining.last().map(point)
    }

    #[inline]
    fn count(self) -> usize {
        self.remaining.len()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.remaining.size_hint()
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>> DoubleEndedIterator for Indices<I> {
    #[inline]
    fn rfold<B, F: FnMut(B, I) -> B>(self, init: B, mut f: F) -> B {
        self.remaining.rfold(init, |acc, x| f(acc, point(x)))
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<I> {
        self.remaining.nth_back(n).map(point)
    }

    #[inline]
    fn next_back(&mut self) -> Option<I> {
        self.remaining.next_back().map(point)
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>> ExactSizeIterator for Indices<I> {
    #[inline]
    fn len(&self) -> usize {
        self.remaining.len()
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>> ::core::iter::FusedIterator for Indices<I> {}

// A slice iterator already knows the remaining length. Keep only the absolute
// front alongside it, so skipping from either end needs no second traversal.
pub(super) struct Enumerated<I, E> {
    front: usize,
    entries: E,
    key: PhantomData<fn(I) -> I>,
}

impl<I, E> Enumerated<I, E> {
    #[inline]
    pub(super) fn new(front: usize, entries: E) -> Self {
        Self {
            front,
            entries,
            key: PhantomData,
        }
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>, E: ExactSizeIterator + DoubleEndedIterator> Iterator
    for Enumerated<I, E>
{
    type Item = (I, E::Item);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let entry = self.entries.next()?;
        let index = self.front;
        self.front += 1;
        Some((point(index), entry))
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        let entry = self.entries.nth(n)?;
        let index = self.front + n;
        self.front = index + 1;
        Some((point(index), entry))
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    #[inline]
    fn count(self) -> usize {
        self.entries.len()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.entries.size_hint()
    }

    #[inline]
    fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
        self.entries.enumerate().fold(init, |acc, (offset, entry)| {
            f(acc, (point(self.front + offset), entry))
        })
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>, E: ExactSizeIterator + DoubleEndedIterator>
    DoubleEndedIterator for Enumerated<I, E>
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let entry = self.entries.next_back()?;
        Some((point(self.front + self.entries.len()), entry))
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        let entry = self.entries.nth_back(n)?;
        Some((point(self.front + self.entries.len()), entry))
    }

    #[inline]
    fn rfold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, mut f: F) -> B {
        self.entries
            .enumerate()
            .rfold(init, |acc, (offset, entry)| {
                f(acc, (point(self.front + offset), entry))
            })
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>, E: ExactSizeIterator + DoubleEndedIterator>
    ExactSizeIterator for Enumerated<I, E>
{
    #[inline]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

impl<
    I: IntPosition<Scalar: UnsignedInt>,
    E: ExactSizeIterator + DoubleEndedIterator + ::core::iter::FusedIterator,
> ::core::iter::FusedIterator for Enumerated<I, E>
{
}
