use ::core::{fmt, marker::PhantomData, sync::atomic::Ordering};

use super::{Native, native::Word};
use crate::value::{Affine, ScalarValue};

/// A quantity or position that can be stored in a native atomic cell.
///
/// This bound is supplied automatically for eligible affine values.
pub trait AtomicValue: Affine<Scalar: Native> + Send + Sync + 'static {}

impl<V: Affine<Scalar: Native> + Send + Sync + 'static> AtomicValue for V {}

// Native ordering panics do not consistently propagate the caller location.
// Check once before entering a native operation, including before any callback.
#[track_caller]
#[inline]
fn check_load(order: Ordering) {
    if matches!(order, Ordering::Release | Ordering::AcqRel) {
        panic!("an atomic load or failed compare-exchange cannot have release ordering");
    }
}

#[track_caller]
#[inline]
fn check_store(order: Ordering) {
    if matches!(order, Ordering::Acquire | Ordering::AcqRel) {
        panic!("an atomic store cannot have acquire ordering");
    }
}

/// A native atomic word whose updates take the domain's displacement type.
///
/// Arithmetic on a position takes its displacement. Methods containing
/// `fetch` return the previous value on success. Use [`Self::wrapping_add`]
/// or [`Self::saturating_add`] when only the update matters.
#[must_use]
#[repr(transparent)]
pub struct Atomic<V: AtomicValue> {
    cell: <V::Scalar as Word>::Cell,
    marker: PhantomData<fn(V) -> V>,
}

#[doc(hidden)]
pub struct Initializer<V, T>(PhantomData<fn(V) -> T>);

#[doc(hidden)]
#[must_use]
#[inline]
pub const fn initializer<V: AtomicValue>(_: &V) -> Initializer<V, V::Scalar> {
    Initializer(PhantomData)
}

// Let the expected Atomic<V> constrain the expression type before
// resolving the width-specific initializer in the second argument.
#[doc(hidden)]
#[inline]
pub const fn from_native<V: AtomicValue>(_: &V, cell: <V::Scalar as Word>::Cell) -> Atomic<V> {
    Atomic {
        cell,
        marker: PhantomData,
    }
}

/// Initialize a cell from a concrete quantity or position, including in
/// statics. The expression is evaluated once.
///
/// ```
/// # #[cfg(target_has_atomic = "32")]
/// # {
/// use core::sync::atomic::Ordering::Relaxed;
/// use sety::{Quantity, atomic::Atomic, unit::Byte};
///
/// type Bytes = Quantity<Byte, u32>;
/// static TOTAL: Atomic<Bytes> = sety::atomic!(Bytes::ZERO);
/// TOTAL.wrapping_add(Bytes::new(8), Relaxed);
/// assert_eq!(TOTAL.load(Relaxed).raw(), 8);
/// # }
/// ```
#[macro_export]
macro_rules! atomic {
    ($value:expr $(,)?) => {{
        let value = $value;

        $crate::atomic::from_native(
            &value,
            $crate::atomic::initializer(&value).init(value.raw()),
        )
    }};
}

impl<V: AtomicValue> Atomic<V> {
    /// Creates a cell containing `value`. For a constant or static initializer,
    /// use [`atomic!`](crate::atomic!).
    #[inline]
    pub fn new(value: V) -> Self {
        from_native(&value, V::Scalar::init(value.raw()))
    }

    /// Consumes the cell and returns the stored value.
    #[must_use]
    #[inline]
    pub fn into_inner(self) -> V {
        V::new(V::Scalar::into_inner(self.cell))
    }

    /// Edit a local copy, committing the result only on normal return.
    #[inline]
    pub fn with_mut<R>(&mut self, f: impl FnOnce(&mut V) -> R) -> R {
        let word = V::Scalar::get_mut(&mut self.cell);
        let mut value = V::new(*word);
        let result = f(&mut value);
        *word = value.raw();
        result
    }

    /// Reads the value with relaxed, acquire or sequentially consistent
    /// ordering.
    ///
    /// # Panics
    ///
    /// Panics if `order` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[must_use]
    #[inline]
    pub fn load(&self, order: Ordering) -> V {
        check_load(order);
        V::new(V::Scalar::load(&self.cell, order))
    }

    /// Writes the value with relaxed, release or sequentially consistent
    /// ordering.
    ///
    /// # Panics
    ///
    /// Panics if `order` is [`Ordering::Acquire`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn store(&self, value: V, order: Ordering) {
        check_store(order);
        V::Scalar::store(&self.cell, value.raw(), order)
    }

    /// Replaces the value and returns the previous value.
    #[inline]
    pub fn swap(&self, value: V, order: Ordering) -> V {
        V::new(V::Scalar::swap(&self.cell, value.raw(), order))
    }

    /// Stores the lesser value and returns the previous value.
    #[inline]
    pub fn fetch_min(&self, value: V, order: Ordering) -> V {
        V::new(V::Scalar::fetch_min(&self.cell, value.raw(), order))
    }

    /// Stores the greater value and returns the previous value.
    #[inline]
    pub fn fetch_max(&self, value: V, order: Ordering) -> V {
        V::new(V::Scalar::fetch_max(&self.cell, value.raw(), order))
    }

    /// Stores `new` if the value equals `old`. Returns the previous value
    /// on success and the observed value on failure.
    ///
    /// # Panics
    ///
    /// Panics if `failure` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn compare_exchange(
        &self,
        old: V,
        new: V,
        success: Ordering,
        failure: Ordering,
    ) -> Result<V, V> {
        check_load(failure);

        V::Scalar::compare_exchange(&self.cell, old.raw(), new.raw(), success, failure)
            .map(V::new)
            .map_err(V::new)
    }

    /// Like [`Self::compare_exchange`], but may fail spuriously.
    ///
    /// # Panics
    ///
    /// Panics if `failure` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn compare_exchange_weak(
        &self,
        old: V,
        new: V,
        success: Ordering,
        failure: Ordering,
    ) -> Result<V, V> {
        check_load(failure);

        V::Scalar::compare_exchange_weak(&self.cell, old.raw(), new.raw(), success, failure)
            .map(V::new)
            .map_err(V::new)
    }

    /// Applies `f` and returns the previous value, retrying on contention.
    /// The callback may run multiple times. Returning `None` refuses the
    /// update and returns that observation as `Err` without writing.
    /// `fetch` orders the initial load and failed attempts. `set` orders
    /// the successful read-modify-write.
    ///
    /// # Panics
    ///
    /// Panics if `fetch` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn try_update(
        &self,
        set: Ordering,
        fetch: Ordering,
        mut f: impl FnMut(V) -> Option<V>,
    ) -> Result<V, V> {
        check_load(fetch);

        V::Scalar::try_update(&self.cell, set, fetch, |x| f(V::new(x)).map(V::raw))
            .map(V::new)
            .map_err(V::new)
    }

    /// Applies `f` and returns the previous value. As with
    /// [`Self::try_update`], the callback may run multiple times. Even an
    /// unchanged result performs a read-modify-write with ordering `set`.
    ///
    /// # Panics
    ///
    /// Panics if `fetch` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn update(&self, set: Ordering, fetch: Ordering, mut f: impl FnMut(V) -> V) -> V {
        check_load(fetch);

        V::new(V::Scalar::update(&self.cell, set, fetch, |x| {
            f(V::new(x)).raw()
        }))
    }

    /// Adds a displacement and returns the previous value. On overflow,
    /// returns the observed value without writing.
    ///
    /// # Panics
    ///
    /// Panics if `fetch` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn try_fetch_add(&self, delta: V::Delta, set: Ordering, fetch: Ordering) -> Result<V, V> {
        check_load(fetch);

        V::Scalar::try_fetch_add(&self.cell, delta.raw(), set, fetch)
            .map(V::new)
            .map_err(V::new)
    }

    /// Subtracts a displacement and returns the previous value. On overflow,
    /// returns the observed value without writing.
    ///
    /// # Panics
    ///
    /// Panics if `fetch` is [`Ordering::Release`] or [`Ordering::AcqRel`].
    #[track_caller]
    #[inline]
    pub fn try_fetch_sub(&self, delta: V::Delta, set: Ordering, fetch: Ordering) -> Result<V, V> {
        check_load(fetch);

        V::Scalar::try_fetch_sub(&self.cell, delta.raw(), set, fetch)
            .map(V::new)
            .map_err(V::new)
    }

    /// Adds a displacement with modular arithmetic and returns the previous
    /// value.
    #[inline]
    pub fn wrapping_fetch_add(&self, delta: V::Delta, order: Ordering) -> V {
        V::new(V::Scalar::fetch_add(&self.cell, delta.raw(), order))
    }

    /// Subtracts a displacement with modular arithmetic and returns the
    /// previous value.
    #[inline]
    pub fn wrapping_fetch_sub(&self, delta: V::Delta, order: Ordering) -> V {
        V::new(V::Scalar::fetch_sub(&self.cell, delta.raw(), order))
    }

    /// Adds a displacement, clamping at the scalar limits. Returns the previous
    /// value.
    #[inline]
    pub fn saturating_fetch_add(&self, delta: V::Delta, order: Ordering) -> V {
        V::new(V::Scalar::saturating_fetch_add(
            &self.cell,
            delta.raw(),
            order,
        ))
    }

    /// Subtracts a displacement, clamping at the scalar limits. Returns the
    /// previous value.
    #[inline]
    pub fn saturating_fetch_sub(&self, delta: V::Delta, order: Ordering) -> V {
        V::new(V::Scalar::saturating_fetch_sub(
            &self.cell,
            delta.raw(),
            order,
        ))
    }

    /// Adds a displacement with modular arithmetic, discarding the previous
    /// value.
    #[inline]
    pub fn wrapping_add(&self, delta: V::Delta, order: Ordering) {
        V::Scalar::fetch_add(&self.cell, delta.raw(), order);
    }

    /// Subtracts a displacement with modular arithmetic, discarding the
    /// previous value.
    #[inline]
    pub fn wrapping_sub(&self, delta: V::Delta, order: Ordering) {
        V::Scalar::fetch_sub(&self.cell, delta.raw(), order);
    }

    /// Adds a displacement and clamps at the scalar limits, discarding the
    /// previous value.
    #[inline]
    pub fn saturating_add(&self, delta: V::Delta, order: Ordering) {
        V::Scalar::saturating_fetch_add(&self.cell, delta.raw(), order);
    }

    /// Subtracts a displacement and clamps at the scalar limits, discarding the
    /// previous value.
    #[inline]
    pub fn saturating_sub(&self, delta: V::Delta, order: Ordering) {
        V::Scalar::saturating_fetch_sub(&self.cell, delta.raw(), order);
    }
}

impl<V: AtomicValue> From<V> for Atomic<V> {
    #[inline]
    fn from(value: V) -> Self {
        Self::new(value)
    }
}

impl<V: AtomicValue + Default> Default for Atomic<V> {
    #[inline]
    fn default() -> Self {
        Self::new(V::default())
    }
}

impl<V: AtomicValue + fmt::Debug> fmt::Debug for Atomic<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Atomic")
            .field(&self.load(Ordering::Relaxed))
            .finish()
    }
}
