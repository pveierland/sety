use ::core::sync::atomic::Ordering;

use crate::Int;

/// Integer with a native atomic of matching width on this target.
#[diagnostic::on_unimplemented(
    message = "`{Self}` has no supported native atomic on this target",
    note = "use an 8-, 16-, 32-, 64- or pointer-width integer with matching target_has_atomic support"
)]
pub trait Native: Int + Word {}

pub trait Word: Sized {
    type Cell: Send
        + Sync
        + Unpin
        + ::core::panic::UnwindSafe
        + ::core::panic::RefUnwindSafe
        + 'static;

    fn init(value: Self) -> Self::Cell;
    fn into_inner(cell: Self::Cell) -> Self;
    fn get_mut(cell: &mut Self::Cell) -> &mut Self;

    #[track_caller]
    fn load(cell: &Self::Cell, order: Ordering) -> Self;

    #[track_caller]
    fn store(cell: &Self::Cell, value: Self, order: Ordering);

    fn swap(cell: &Self::Cell, value: Self, order: Ordering) -> Self;

    #[track_caller]
    fn compare_exchange(
        cell: &Self::Cell,
        old: Self,
        new: Self,
        success: Ordering,
        failure: Ordering,
    ) -> Result<Self, Self>;

    #[track_caller]
    fn compare_exchange_weak(
        cell: &Self::Cell,
        old: Self,
        new: Self,
        success: Ordering,
        failure: Ordering,
    ) -> Result<Self, Self>;

    fn fetch_min(cell: &Self::Cell, value: Self, order: Ordering) -> Self;
    fn fetch_max(cell: &Self::Cell, value: Self, order: Ordering) -> Self;
    fn fetch_add(cell: &Self::Cell, value: Self, order: Ordering) -> Self;
    fn fetch_sub(cell: &Self::Cell, value: Self, order: Ordering) -> Self;

    fn try_update(
        cell: &Self::Cell,
        set: Ordering,
        fetch: Ordering,
        f: impl FnMut(Self) -> Option<Self>,
    ) -> Result<Self, Self>;

    fn update(
        cell: &Self::Cell,
        set: Ordering,
        fetch: Ordering,
        f: impl FnMut(Self) -> Self,
    ) -> Self;

    fn try_fetch_add(
        cell: &Self::Cell,
        delta: Self,
        set: Ordering,
        fetch: Ordering,
    ) -> Result<Self, Self>;

    fn try_fetch_sub(
        cell: &Self::Cell,
        delta: Self,
        set: Ordering,
        fetch: Ordering,
    ) -> Result<Self, Self>;

    fn saturating_fetch_add(cell: &Self::Cell, delta: Self, order: Ordering) -> Self;
    fn saturating_fetch_sub(cell: &Self::Cell, delta: Self, order: Ordering) -> Self;
}

macro_rules! native {
    ($width:literal, $word:ty, $cell:ident) => {
        #[cfg(target_has_atomic = $width)]
        impl Native for $word {}

        #[cfg(target_has_atomic = $width)]
        impl Word for $word {
            type Cell = ::core::sync::atomic::$cell;

            #[inline]
            fn init(value: Self) -> Self::Cell {
                Self::Cell::new(value)
            }

            #[inline]
            fn into_inner(cell: Self::Cell) -> Self {
                cell.into_inner()
            }

            #[inline]
            fn get_mut(cell: &mut Self::Cell) -> &mut Self {
                cell.get_mut()
            }

            #[inline]
            fn load(cell: &Self::Cell, order: Ordering) -> Self {
                cell.load(order)
            }

            #[inline]
            fn store(cell: &Self::Cell, value: Self, order: Ordering) {
                cell.store(value, order)
            }

            #[inline]
            fn swap(cell: &Self::Cell, value: Self, order: Ordering) -> Self {
                cell.swap(value, order)
            }

            #[inline]
            fn compare_exchange(
                cell: &Self::Cell,
                old: Self,
                new: Self,
                success: Ordering,
                failure: Ordering,
            ) -> Result<Self, Self> {
                cell.compare_exchange(old, new, success, failure)
            }

            #[inline]
            fn compare_exchange_weak(
                cell: &Self::Cell,
                old: Self,
                new: Self,
                success: Ordering,
                failure: Ordering,
            ) -> Result<Self, Self> {
                cell.compare_exchange_weak(old, new, success, failure)
            }

            #[inline]
            fn fetch_min(cell: &Self::Cell, value: Self, order: Ordering) -> Self {
                cell.fetch_min(value, order)
            }

            #[inline]
            fn fetch_max(cell: &Self::Cell, value: Self, order: Ordering) -> Self {
                cell.fetch_max(value, order)
            }

            #[inline]
            fn fetch_add(cell: &Self::Cell, value: Self, order: Ordering) -> Self {
                cell.fetch_add(value, order)
            }

            #[inline]
            fn fetch_sub(cell: &Self::Cell, value: Self, order: Ordering) -> Self {
                cell.fetch_sub(value, order)
            }

            #[inline]
            fn try_update(
                cell: &Self::Cell,
                set: Ordering,
                fetch: Ordering,
                f: impl FnMut(Self) -> Option<Self>,
            ) -> Result<Self, Self> {
                cell.try_update(set, fetch, f)
            }

            #[inline]
            fn update(
                cell: &Self::Cell,
                set: Ordering,
                fetch: Ordering,
                f: impl FnMut(Self) -> Self,
            ) -> Self {
                cell.update(set, fetch, f)
            }

            #[inline]
            fn try_fetch_add(
                cell: &Self::Cell,
                delta: Self,
                set: Ordering,
                fetch: Ordering,
            ) -> Result<Self, Self> {
                cell.try_update(set, fetch, |x| x.checked_add(delta))
            }

            #[inline]
            fn try_fetch_sub(
                cell: &Self::Cell,
                delta: Self,
                set: Ordering,
                fetch: Ordering,
            ) -> Result<Self, Self> {
                cell.try_update(set, fetch, |x| x.checked_sub(delta))
            }

            // Even an unchanged value must participate in the ordered RMW.
            #[inline]
            fn saturating_fetch_add(cell: &Self::Cell, delta: Self, order: Ordering) -> Self {
                cell.update(order, Ordering::Relaxed, |x| x.saturating_add(delta))
            }

            #[inline]
            fn saturating_fetch_sub(cell: &Self::Cell, delta: Self, order: Ordering) -> Self {
                cell.update(order, Ordering::Relaxed, |x| x.saturating_sub(delta))
            }
        }

        #[cfg(target_has_atomic = $width)]
        impl<V: super::AtomicValue<Scalar = $word>> super::Initializer<V, $word> {
            #[inline]
            pub const fn init(self, raw: $word) -> ::core::sync::atomic::$cell {
                ::core::sync::atomic::$cell::new(raw)
            }
        }
    };
}

native!("8", i8, AtomicI8);
native!("8", u8, AtomicU8);
native!("16", i16, AtomicI16);
native!("16", u16, AtomicU16);
native!("32", i32, AtomicI32);
native!("32", u32, AtomicU32);
native!("64", i64, AtomicI64);
native!("64", u64, AtomicU64);
native!("ptr", isize, AtomicIsize);
native!("ptr", usize, AtomicUsize);
