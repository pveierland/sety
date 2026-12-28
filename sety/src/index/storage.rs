use crate::{Position, UnsignedInt, core::seal::Integer, value::IntPosition};

pub(super) trait Origin {
    fn base(&self) -> usize;
    fn start<I: IntPosition<Scalar: UnsignedInt>>(&self) -> I;
}

impl Origin for () {
    #[inline]
    fn base(&self) -> usize {
        0
    }

    #[inline]
    fn start<I: IntPosition<Scalar: UnsignedInt>>(&self) -> I {
        I::ORIGIN
    }
}

impl Origin for usize {
    #[inline]
    fn base(&self) -> usize {
        *self
    }

    #[inline]
    fn start<I: IntPosition<Scalar: UnsignedInt>>(&self) -> I {
        point(*self)
    }
}

// Binding checks the exclusive end once. Every coordinate in any
// subsequent window, including the empty cursor at its end, fits.
#[inline]
pub(super) fn point<I: IntPosition<Scalar: UnsignedInt>>(x: usize) -> I {
    I::from_core(Position::new(I::Scalar::from_valid_index(x)))
}

// Generate the same inherent API on each concrete storage type. A zero-sized
// origin leaves full views the size of a slice reference. Shared views
// return their stored borrow. Writable storage supplies a shorter reborrow.
macro_rules! storage {
    (
        $(#[$meta:meta])* $name:ident $(<$life:lifetime>)?,
        $storage:ty, $origin:ty, $out:lifetime, |$view:ident| $slice:expr
    ) => {
        $(#[$meta])*
        #[must_use]
        pub struct $name<$($life,)? I, T> {
            entries: $storage,
            origin: $origin,
            key: PhantomData<fn(I) -> I>,
        }

        impl<$($life,)? I, T> $name<$($life,)? I, T> {
            #[inline]
            pub(super) fn bind(entries: $storage, origin: $origin) -> Self
            where
                I: IntPosition<Scalar: UnsignedInt>,
            {
                Self { entries, origin, key: PhantomData }
            }

            #[inline]
            fn domain(&self) -> Range<usize> {
                let start = self.origin.base();
                start..start + self.entries.len()
            }
        }

        impl<$($life,)? I: IntPosition<Scalar: UnsignedInt>, T> $name<$($life,)? I, T> {
            /// Exposes only the visible entries with ordinary zero-based indices.
            #[must_use]
            #[inline]
            pub fn as_slice(&self) -> &$out [T] {
                let $view = self;
                $slice
            }

            /// First coordinate of the view, even for an empty cursor.
            #[must_use]
            #[inline]
            pub fn start(&self) -> I {
                self.origin.start()
            }

            /// Exclusive end in the original coordinate system.
            #[must_use]
            #[inline]
            pub fn end(&self) -> I {
                point(self.domain().end)
            }

            /// Half-open bounds in the original coordinate system.
            #[must_use]
            #[inline]
            pub fn bounds(&self) -> Range<I> {
                self.start()..self.end()
            }

            /// Returns the first visible position, if any.
            #[must_use]
            #[inline]
            pub fn first_index(&self) -> Option<I> {
                self.domain().next().map(point)
            }

            /// Returns the last visible position, if any.
            #[must_use]
            #[inline]
            pub fn last_index(&self) -> Option<I> {
                self.domain().next_back().map(point)
            }

            /// Number of visible entries in the position's linked extent type.
            #[must_use]
            #[inline]
            pub fn len(&self) -> crate::value::ExtentOf<I> {
                crate::value::ExtentOf::<I>::from_core(Quantity::new(
                    I::Scalar::from_valid_index(self.entries.len()),
                ))
            }

            /// Returns whether there are no visible entries.
            #[must_use]
            #[inline]
            pub fn is_empty(&self) -> bool {
                self.entries.is_empty()
            }

            /// Select an entry or an ordinary subslice using absolute coordinates.
            #[must_use]
            #[inline]
            pub fn get<K: SliceKey<I>>(&self, k: K) -> Option<&$out <K::Raw as SliceIndex<[T]>>::Output>
            where
                K::Raw: SliceIndex<[T]>,
            {
                self.entries.get(k.resolve(self.domain())?)
            }

            /// Iterate over absolute keys independently of the storage borrow.
            #[inline]
            pub fn indices(&self) -> Indices<I> {
                Indices::new(self.domain())
            }

            /// Borrows the visible entries in order.
            #[inline]
            pub fn iter(&self) -> ::core::slice::Iter<$out, T> {
                self.as_slice().iter()
            }

            /// Pair each entry with its absolute position.
            #[must_use = "the iterator only visits entries when consumed"]
            #[inline]
            pub fn iter_enumerated(
                &self,
            ) -> impl DoubleEndedIterator<Item = (I, &$out T)>
                + ExactSizeIterator
                + ::core::iter::FusedIterator
                + use<$out, I, T>
            {
                super::iter::Enumerated::new(self.origin.base(), self.iter())
            }

            /// Select a subview while retaining its absolute coordinates.
            #[must_use]
            #[inline]
            pub fn window<K: SliceKey<I, Raw = Range<usize>>>(&self, key: K) -> Option<Window<$out, I, T>> {
                Window::select(self.as_slice(), self.domain(), key)
            }

            /// Splits at an absolute coordinate, including either endpoint.
            #[must_use]
            #[inline]
            pub fn split_at(&self, at: I) -> Option<(Window<$out, I, T>, Window<$out, I, T>)> {
                let base = self.origin.base();
                let cut = at.raw().host()?;
                let (left, right) = self.as_slice().split_at_checked(cut.checked_sub(base)?)?;
                Some((Window::bind(left, base), Window::bind(right, cut)))
            }
        }

        impl<$($life,)? I: IntPosition<Scalar: UnsignedInt>, T, K: SliceKey<I>> Index<K> for $name<$($life,)? I, T>
        where
            K::Raw: SliceIndex<[T]>,
        {
            type Output = <K::Raw as SliceIndex<[T]>>::Output;
            #[track_caller]
            #[inline]
            fn index(&self, k: K) -> &Self::Output {
                let domain = self.domain();
                let raw = k.__sety_index(domain.clone());
                match self.entries.get(raw) {
                    Some(value) => value,
                    None => super::key::invalid_selector(domain),
                }
            }
        }

        impl<$($life,)? I, T: ::core::fmt::Debug> ::core::fmt::Debug for $name<$($life,)? I, T> {
            fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                f.debug_struct(stringify!($name))
                    .field("bounds", &self.domain())
                    .field("entries", &self.entries)
                    .finish()
            }
        }

        impl<'a, $($life,)? I, T: 'a> IntoIterator for &'a $name<$($life,)? I, T> {
            type Item = &'a T;
            type IntoIter = ::core::slice::Iter<'a, T>;
            #[inline]
            fn into_iter(self) -> Self::IntoIter { self.entries.iter() }
        }
    };
}

macro_rules! writable {
    ($name:ident $(<$life:lifetime>)?) => {
        impl<$($life,)? I: IntPosition<Scalar: UnsignedInt>, T> $name<$($life,)? I, T> {
            /// Exclusively borrows the visible entries as a zero-based slice.
            #[must_use]
            #[inline]
            pub fn as_mut_slice(&mut self) -> &mut [T] {
                self.entries.as_mut()
            }

            /// Selects an entry or subslice for mutation using absolute positions.
            #[must_use]
            #[inline]
            pub fn get_mut<K: SliceKey<I>>(
                &mut self,
                k: K,
            ) -> Option<&mut <K::Raw as SliceIndex<[T]>>::Output>
            where
                K::Raw: SliceIndex<[T]>,
            {
                let raw = k.resolve(self.domain())?;
                self.entries.get_mut(raw)
            }

            /// Exclusively borrows the visible entries in order.
            #[inline]
            pub fn iter_mut(&mut self) -> ::core::slice::IterMut<'_, T> {
                self.as_mut_slice().iter_mut()
            }

            /// Pairs each mutable entry with its absolute position.
            #[must_use = "the iterator only visits entries when consumed"]
            #[inline]
            pub fn iter_enumerated_mut(
                &mut self,
            ) -> impl DoubleEndedIterator<Item = (I, &mut T)>
                + ExactSizeIterator
                + ::core::iter::FusedIterator
                + use<'_, I, T>
            {
                super::iter::Enumerated::new(self.origin.base(), self.iter_mut())
            }

            /// Exclusively reborrow an interval in parent coordinates.
            #[must_use]
            #[inline]
            pub fn window_mut<K: SliceKey<I, Raw = Range<usize>>>(&mut self, key: K) -> Option<WindowMut<'_, I, T>> {
                let domain = self.domain();
                WindowMut::select(self.as_mut_slice(), domain, key)
            }

            /// Borrows two disjoint windows split at an absolute coordinate.
            #[must_use]
            #[inline]
            pub fn split_at_mut(&mut self, at: I) -> Option<(WindowMut<'_, I, T>, WindowMut<'_, I, T>)> {
                let base = self.origin.base();
                let cut = at.raw().host()?;
                let (left, right) = self.as_mut_slice().split_at_mut_checked(cut.checked_sub(base)?)?;
                Some((WindowMut::bind(left, base), WindowMut::bind(right, cut)))
            }
        }

        impl<$($life,)? I: IntPosition<Scalar: UnsignedInt>, T, K: SliceKey<I>> IndexMut<K> for $name<$($life,)? I, T>
        where
            K::Raw: SliceIndex<[T]>,
        {
            #[track_caller]
            #[inline]
            fn index_mut(&mut self, k: K) -> &mut Self::Output {
                let domain = self.domain();
                let raw = k.__sety_index(domain.clone());
                match self.entries.get_mut(raw) {
                    Some(value) => value,
                    None => super::key::invalid_selector(domain),
                }
            }
        }

        impl<'a, $($life,)? I, T: 'a> IntoIterator for &'a mut $name<$($life,)? I, T> {
            type Item = &'a mut T;
            type IntoIter = ::core::slice::IterMut<'a, T>;
            #[inline]
            fn into_iter(self) -> Self::IntoIter { self.entries.iter_mut() }
        }
    };
}

// Consuming an exclusive view transfers its original borrow to the result.
macro_rules! exclusive {
    ($name:ident, $shared:ident) => {
        impl<'s, I: IntPosition<Scalar: UnsignedInt>, T> $name<'s, I, T> {
            /// Reborrows this view as a shared view with the same bounds.
            #[inline]
            pub fn view(&self) -> $shared<'_, I, T> {
                $shared::bind(self.entries, self.origin)
            }

            /// Returns the visible slice with its original exclusive lifetime.
            #[must_use]
            #[inline]
            pub fn into_slice(self) -> &'s mut [T] {
                self.entries
            }

            /// Consumes the view to borrow an entry or subslice for its full lifetime.
            #[must_use]
            #[inline]
            pub fn into_mut<K: SliceKey<I>>(
                self,
                key: K,
            ) -> Option<&'s mut <K::Raw as SliceIndex<[T]>>::Output>
            where
                K::Raw: SliceIndex<[T]>,
            {
                let raw = key.resolve(self.domain())?;
                self.entries.get_mut(raw)
            }

            /// Narrows this view while retaining its original exclusive lifetime.
            #[must_use]
            #[inline]
            pub fn into_window<K: SliceKey<I, Raw = Range<usize>>>(
                self,
                key: K,
            ) -> Option<WindowMut<'s, I, T>> {
                let domain = self.domain();
                WindowMut::select(self.entries, domain, key)
            }
        }
    };
}

pub(super) use exclusive;
pub(super) use storage;
pub(super) use writable;
