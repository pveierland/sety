use ::core::{
    marker::PhantomData,
    ops::{Index, IndexMut, Range},
    slice::SliceIndex,
};

use super::{
    Indices, SliceKey,
    storage::{Origin, exclusive, point, storage, writable},
};
use crate::{
    Error, Quantity, UnsignedInt,
    core::seal::Integer,
    value::{IntPosition, Value},
};

storage!(
    /// Shared slice retaining its parent coordinates.
    Window<'s>, &'s [T], usize, 's, |view| view.entries
);

storage!(
    /// Exclusive slice retaining its parent coordinates.
    WindowMut<'s>, &'s mut [T], usize, '_, |view| &*view.entries
);

exclusive!(WindowMut, Window);
writable!(WindowMut<'s>);
impl<I, T> Copy for Window<'_, I, T> {}

impl<I, T> Clone for Window<'_, I, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

#[inline]
fn checked_origin<I: IntPosition<Scalar: UnsignedInt>>(
    start: I,
    len: usize,
) -> Result<usize, Error> {
    let base = start.raw().host().ok_or(Error::Overflow)?;
    let end = base.checked_add(len).ok_or(Error::Overflow)?;
    I::Scalar::coord(end).ok_or(Error::Overflow)?;
    Ok(base)
}

impl<'a, I: IntPosition<Scalar: UnsignedInt>, T> Window<'a, I, T> {
    /// Associates entries with consecutive coordinates beginning at `start`.
    /// Returns [`Error::Overflow`] if either endpoint cannot be represented
    /// in both the key type and `usize`.
    #[inline]
    pub fn try_at(start: I, entries: &'a [T]) -> Result<Self, Error> {
        let base = checked_origin(start, entries.len())?;
        Ok(Self::bind(entries, base))
    }

    #[inline]
    pub(super) fn select<K: SliceKey<I, Raw = Range<usize>>>(
        entries: &'a [T],
        domain: Range<usize>,
        key: K,
    ) -> Option<Self> {
        let base = domain.start;
        let range = key.resolve(domain)?;
        let relative = range.start;

        // A custom selector can return any range. Validate before adding
        // offsets.
        let selected = entries.get(range)?;

        Some(Self::bind(selected, base + relative))
    }
}

impl<'a, I: IntPosition<Scalar: UnsignedInt>, T> WindowMut<'a, I, T> {
    /// Associates entries with consecutive coordinates beginning at `start`.
    /// Returns [`Error::Overflow`] if either endpoint cannot be represented
    /// in both the key type and `usize`.
    #[inline]
    pub fn try_at(start: I, entries: &'a mut [T]) -> Result<Self, Error> {
        let base = checked_origin(start, entries.len())?;
        Ok(Self::bind(entries, base))
    }

    #[inline]
    pub(super) fn select<K: SliceKey<I, Raw = Range<usize>>>(
        entries: &'a mut [T],
        domain: Range<usize>,
        key: K,
    ) -> Option<Self> {
        let base = domain.start;
        let range = key.resolve(domain)?;
        let relative = range.start;
        let selected = entries.get_mut(range)?;
        Some(Self::bind(selected, base + relative))
    }
}
