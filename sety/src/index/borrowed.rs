use ::core::{
    marker::PhantomData,
    ops::{Index, IndexMut, Range},
    slice::SliceIndex,
};

use super::{
    Indices, SliceKey, Window, WindowMut,
    storage::{Origin, exclusive, point, storage, writable},
};
use crate::{
    ElementUnit, Error, Quantity, UnsignedInt, WidensTo,
    core::seal::Integer,
    value::{IntPosition, Value},
};

storage!(
    /// Shared slice starting at zero.
    Indexed<'s>, &'s [T], (), 's, |view| view.entries
);

storage!(
    /// Exclusive slice starting at zero.
    IndexedMut<'s>, &'s mut [T], (), '_, |view| &*view.entries
);

exclusive!(IndexedMut, Indexed);
writable!(IndexedMut<'s>);
impl<I, T> Copy for Indexed<'_, I, T> {}

impl<I, T> Clone for Indexed<'_, I, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

macro_rules! borrow {
    ($view:ident $(, $mutable:ident)?) => {
        impl<'a, I: IntPosition<Scalar: UnsignedInt>, T> $view<'a, I, T> {
            /// Bind a parallel column to this position type. The caller chooses
            /// the correspondence between keys and entries. Returns
            /// [`Error::Overflow`] if the exclusive endpoint does not fit.
            #[inline]
            pub fn try_associate(entries: &'a $($mutable)? [T]) -> Result<Self, Error> {
                I::Scalar::coord(entries.len()).ok_or(Error::Overflow)?;
                Ok(Self::bind(entries, ()))
            }

            /// Bind entries ordered by this position type, starting at zero.
            #[inline]
            pub fn associate(entries: &'a $($mutable)? [T]) -> Self
            where
                usize: WidensTo<I::Scalar>,
            {
                Self::bind(entries, ())
            }
        }
    };
}

borrow!(Indexed);
borrow!(IndexedMut, mut);

mod sealed {
    pub trait Slice<T> {}

    impl<T> Slice<T> for [T] {}
}

/// Bind a slice using the model associated with the position's element unit.
/// This sealed trait is implemented only for slices.
pub trait SliceExt<T: 'static>: sealed::Slice<T> + AsRef<[T]> + AsMut<[T]> {
    /// Binds the slice to positions counting this element type.
    #[inline]
    fn indexed<I: IntPosition<Unit: ElementUnit<Element = T>, Scalar: UnsignedInt>>(
        &self,
    ) -> Indexed<'_, I, T>
    where
        usize: WidensTo<I::Scalar>,
    {
        Indexed::associate(self.as_ref())
    }

    /// Exclusively binds the slice to positions counting this element type.
    #[inline]
    fn indexed_mut<I: IntPosition<Unit: ElementUnit<Element = T>, Scalar: UnsignedInt>>(
        &mut self,
    ) -> IndexedMut<'_, I, T>
    where
        usize: WidensTo<I::Scalar>,
    {
        IndexedMut::associate(self.as_mut())
    }

    /// Binds the slice if its exclusive endpoint fits the position type.
    #[inline]
    fn try_indexed<I: IntPosition<Unit: ElementUnit<Element = T>, Scalar: UnsignedInt>>(
        &self,
    ) -> Result<Indexed<'_, I, T>, Error> {
        Indexed::try_associate(self.as_ref())
    }

    /// Exclusively binds the slice if its exclusive endpoint fits the position
    /// type.
    #[inline]
    fn try_indexed_mut<I: IntPosition<Unit: ElementUnit<Element = T>, Scalar: UnsignedInt>>(
        &mut self,
    ) -> Result<IndexedMut<'_, I, T>, Error> {
        IndexedMut::try_associate(self.as_mut())
    }
}

impl<T: 'static> SliceExt<T> for [T] {}
