use ::core::{
    hash::{Hash, Hasher},
    marker::PhantomData,
    ops::{Index, IndexMut, Range},
    slice::SliceIndex,
};

use super::{
    Indexed, IndexedMut, Indices, SliceKey, Window, WindowMut,
    storage::{Origin, point, storage, writable},
};
use crate::{
    Error, Quantity, UnsignedInt, WidensTo,
    core::seal::Integer,
    value::{IntPosition, Value},
};

storage!(
    /// Fixed-length storage which retains its vector allocation.
    IndexTable,
    alloc::vec::Vec<T>,
    (), '_, |view| view.entries.as_slice()
);

writable!(IndexTable);

/// A vector whose exclusive end would overflow the key.
pub struct TableError<T> {
    entries: alloc::vec::Vec<T>,
}

impl<T> TableError<T> {
    /// Returns [`Error::Overflow`] for the unrepresentable exclusive endpoint.
    #[must_use]
    #[inline]
    pub const fn error(&self) -> Error {
        Error::Overflow
    }

    /// Recovers the original vector, including its allocation and capacity.
    #[must_use]
    #[inline]
    pub fn into_vec(self) -> alloc::vec::Vec<T> {
        self.entries
    }
}

impl<T> ::core::fmt::Debug for TableError<T> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.debug_struct("TableError")
            .field("error", &self.error())
            .field("len", &self.entries.len())
            .finish()
    }
}

impl<T> ::core::fmt::Display for TableError<T> {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("table length exceeds the index range")
    }
}

impl<T> ::core::error::Error for TableError<T> {}

impl<T> From<TableError<T>> for Error {
    #[inline]
    fn from(error: TableError<T>) -> Self {
        error.error()
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>, T> Default for IndexTable<I, T> {
    #[inline]
    fn default() -> Self {
        Self::bind(alloc::vec::Vec::new(), ())
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>, T: Clone> Clone for IndexTable<I, T> {
    #[inline]
    fn clone(&self) -> Self {
        Self::bind(self.entries.clone(), ())
    }

    #[inline]
    fn clone_from(&mut self, source: &Self) {
        self.entries.clone_from(&source.entries);
    }
}

impl<I, T: PartialEq> PartialEq for IndexTable<I, T> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.entries == other.entries
    }
}

impl<I, T: Eq> Eq for IndexTable<I, T> {}

impl<I, T: Hash> Hash for IndexTable<I, T> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.entries.hash(state);
    }
}

impl<I: IntPosition<Scalar: UnsignedInt>, T> IndexTable<I, T> {
    /// Binds an existing vector to its position type without reallocating.
    #[inline]
    pub fn from_vec(v: alloc::vec::Vec<T>) -> Self
    where
        usize: WidensTo<I::Scalar>,
    {
        Self::bind(v, ())
    }

    /// Binds the vector or returns it inside [`TableError`] on length overflow.
    #[inline]
    pub fn try_from_vec(v: alloc::vec::Vec<T>) -> Result<Self, TableError<T>> {
        if I::Scalar::coord(v.len()).is_none() {
            return Err(TableError { entries: v });
        }

        Ok(Self::bind(v, ()))
    }

    /// Borrows the entire table using its current positions.
    #[inline]
    pub fn view(&self) -> Indexed<'_, I, T> {
        Indexed::bind(self.entries.as_slice(), ())
    }

    /// Exclusively borrows the entire table using its current positions.
    #[inline]
    pub fn view_mut(&mut self) -> IndexedMut<'_, I, T> {
        IndexedMut::bind(self.entries.as_mut_slice(), ())
    }

    /// Recovers the original vector, including its allocation and capacity.
    #[must_use]
    #[inline]
    pub fn into_vec(self) -> alloc::vec::Vec<T> {
        self.entries
    }
}
