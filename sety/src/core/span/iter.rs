use ::core::{fmt, iter::FusedIterator, marker::PhantomData};

use super::super::{
    CoreSpan, CoreSpanOf, Int, Position, Quantity, Scalar, WidensTo, scalar,
    seal::Integer,
    value::{self, IntPosition, ScalarValue, Value},
};

type Width<P> = <<P as ScalarValue>::Scalar as Int>::Unsigned;
type Extent<P> = Quantity<<P as value::Affine>::Unit, Width<P>>;

#[derive(Clone, Copy)]
enum Side {
    Front,
    Back,
}

struct Cursor<P: IntPosition> {
    remaining: CoreSpanOf<P>,
    key: PhantomData<fn(P) -> P>,
}

impl<P: IntPosition> Clone for Cursor<P> {
    #[inline]
    fn clone(&self) -> Self {
        Self { ..*self }
    }
}

impl<P: IntPosition> Cursor<P> {
    #[inline]
    fn new<H: value::Span<Position = P>>(span: H) -> Self {
        Self {
            remaining: span.into_core(),
            key: PhantomData,
        }
    }

    // Skip a distance from the chosen end. A failed skip consumes the
    // remainder, leaving the cursor at the opposite endpoint.
    #[inline]
    fn skip(&mut self, distance: Option<Extent<P>>, side: Side) {
        let span = &mut self.remaining;

        match side {
            Side::Front => {
                span.0[0] = distance
                    .and_then(|n| span.start().checked_add_unsigned(n))
                    .unwrap_or(span.end())
                    .min(span.end());
            }
            Side::Back => {
                span.0[1] = distance
                    .and_then(|n| span.end().checked_sub_unsigned(n))
                    .unwrap_or(span.start())
                    .max(span.start());
            }
        }
    }
}

/// Positions in a half-open span, from either end.
///
/// Counting panics if the remaining length exceeds `usize::MAX`.
#[must_use]
pub struct Iter<P: IntPosition>(Cursor<P>);

/// Adjacent nonempty spans partitioned from the original start.
///
/// The final span may be short even when it is visited first in reverse.
/// Counting panics if the remaining chunk count exceeds `usize::MAX`.
#[must_use]
pub struct Chunks<H: value::Span> {
    cursor: Cursor<H::Position>,
    step: Extent<H::Position>,
    key: PhantomData<fn(H) -> H>,
}

impl<P: IntPosition> Iter<P> {
    #[doc(hidden)]
    #[inline]
    pub fn new<H: value::Span<Position = P>>(span: H) -> Self {
        Self(Cursor::new(span))
    }

    #[inline]
    fn remaining_count(&self) -> Width<P> {
        self.0.remaining.len().raw()
    }

    #[inline]
    fn fold_from<B>(self, side: Side, init: B, f: impl FnMut(B, P) -> B) -> B {
        let span = self.0.remaining;

        let points = span
            .start()
            .raw()
            .range(span.end().raw())
            .map(|x| P::from_core(Position::new(x)));

        match side {
            Side::Front => points.fold(init, f),
            Side::Back => points.rfold(init, f),
        }
    }

    #[inline]
    fn take_at(&mut self, n: usize, side: Side) -> Option<P> {
        if n != 0 {
            self.0.skip(Width::<P>::coord(n).map(Quantity::new), side);
        }

        let span = &mut self.0.remaining;
        let start = span.start();

        if start >= span.end() {
            return None;
        }

        let point = match side {
            Side::Front => {
                span.0[0] = start.checked_add(Quantity::ONE)?;
                start
            }
            Side::Back => {
                let last = span.end().checked_sub(Quantity::ONE)?;
                span.0[1] = last;
                last
            }
        };

        Some(P::from_core(point))
    }
}

impl<H: value::Span> Chunks<H> {
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn new(span: H, n: value::ExtentOf<H::Position>) -> Option<Self> {
        let step = n.into_core();

        if step.is_zero() {
            return None;
        }

        Some(Self {
            cursor: Cursor::new(span),
            step,
            key: PhantomData,
        })
    }

    #[inline]
    fn remaining_count(&self) -> Width<H::Position> {
        let len = self.cursor.remaining.len().raw();
        let step = self.step.raw();
        let whole = scalar::div(len, step);

        if scalar::is_zero(scalar::rem(len, step)) {
            whole
        } else {
            scalar::add(whole, Width::<H::Position>::ONE)
        }
    }

    #[inline]
    fn fold_from<B>(mut self, side: Side, mut acc: B, mut f: impl FnMut(B, H) -> B) -> B {
        match side {
            Side::Front => {
                for chunk in self {
                    acc = f(acc, chunk);
                }
            }
            Side::Back => {
                // Only the last chunk can be short. Divide once for that
                // chunk, then walk backward by whole steps.
                if let Some(tail) = self.next_back() {
                    acc = f(acc, tail);
                }

                let mut span = self.cursor.remaining;

                while span.start() < span.end() {
                    let start = span.end().saturating_sub_unsigned(self.step);
                    acc = f(acc, H::from_core(CoreSpan([start, span.end()])));
                    span.0[1] = start;
                }
            }
        }

        acc
    }

    #[inline]
    fn take_at(&mut self, n: usize, side: Side) -> Option<H> {
        let item = match side {
            Side::Front => {
                if n != 0 {
                    let skip =
                        Width::<H::Position>::coord(n).and_then(|i| self.step.checked_mul(i));

                    self.cursor.skip(skip, Side::Front);
                }

                let span = &mut self.cursor.remaining;
                let first = span.first()?;
                let limit = first.saturating_add_unsigned(self.step).min(span.end());
                span.0[0] = limit;
                CoreSpan([first, limit])
            }
            Side::Back => {
                if self.cursor.remaining.is_empty() {
                    return None;
                }

                // The tail can be short. All earlier chunks are whole steps.
                let remainder = scalar::rem(self.cursor.remaining.len().raw(), self.step.raw());

                let tail = if scalar::is_zero(remainder) {
                    self.step
                } else {
                    Quantity::new(remainder)
                };

                let length = if n == 0 {
                    tail
                } else {
                    let skip = Width::<H::Position>::coord(n - 1)
                        .and_then(|i| self.step.checked_mul(i))
                        .and_then(|whole| whole.checked_add(tail));

                    self.cursor.skip(skip, Side::Back);

                    if self.cursor.remaining.is_empty() {
                        return None;
                    }

                    self.step
                };

                let span = &mut self.cursor.remaining;

                let limit = span.end();
                let first = limit.checked_sub_unsigned(length)?;
                span.0[1] = first;
                CoreSpan([first, limit])
            }
        };

        Some(H::from_core(item))
    }
}

impl<P: IntPosition> Clone for Iter<P> {
    #[inline]
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<H: value::Span> Clone for Chunks<H> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            cursor: self.cursor.clone(),
            ..*self
        }
    }
}

impl<P: IntPosition> fmt::Debug for Iter<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Iter")
            .field("remaining", &self.0.remaining)
            .finish()
    }
}

impl<H: value::Span> fmt::Debug for Chunks<H> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Chunks")
            .field("remaining", &self.cursor.remaining)
            .field("step", &self.step)
            .finish()
    }
}

macro_rules! traversal {
    ($iter:ident,$t:ident:$bound:path,$p:ty) => {
        impl<$t: $bound> Iterator for $iter<$t> {
            type Item = $t;

            #[inline]
            fn next(&mut self) -> Option<Self::Item> {
                self.take_at(0, Side::Front)
            }

            #[inline]
            fn nth(&mut self, n: usize) -> Option<Self::Item> {
                self.take_at(n, Side::Front)
            }

            #[inline]
            fn fold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, f: F) -> B {
                self.fold_from(Side::Front, init, f)
            }

            #[inline]
            fn last(mut self) -> Option<Self::Item> {
                self.next_back()
            }

            #[inline]
            #[track_caller]
            fn count(self) -> usize {
                self.remaining_count()
                    .host()
                    .expect("iterator count exceeds usize")
            }

            #[inline]
            fn size_hint(&self) -> (usize, Option<usize>) {
                let count = self.remaining_count().host();
                (count.unwrap_or(usize::MAX), count)
            }
        }

        impl<$t: $bound> DoubleEndedIterator for $iter<$t> {
            #[inline]
            fn rfold<B, F: FnMut(B, Self::Item) -> B>(self, init: B, f: F) -> B {
                self.fold_from(Side::Back, init, f)
            }

            #[inline]
            fn next_back(&mut self) -> Option<Self::Item> {
                self.take_at(0, Side::Back)
            }

            #[inline]
            fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
                self.take_at(n, Side::Back)
            }
        }

        impl<$t: $bound> FusedIterator for $iter<$t> {}

        impl<$t: $bound> ExactSizeIterator for $iter<$t>
        where
            Width<$p>: WidensTo<usize>,
        {
            #[inline]
            fn len(&self) -> usize {
                self.remaining_count().into()
            }
        }
    };
}

traversal!(Iter,P:IntPosition,P);
traversal!(Chunks,H:value::Span,H::Position);
