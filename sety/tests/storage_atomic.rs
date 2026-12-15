#![cfg_attr(sety_nightly, feature(const_trait_impl))]
#![cfg(feature = "atomic")]
use std::{
    panic::{RefUnwindSafe, UnwindSafe},
    sync::atomic::Ordering::*,
};

use sety::{
    Frame, Position, Quantity,
    atomic::{Atomic, AtomicValue, Native},
    unit::{Bit, Byte},
    value::Affine,
};

struct File;

impl Frame for File {
    type Base = Bit;
}

// The public blanket implementation must suffice in generic callers.
fn assert_cell_traits<V: Affine<Scalar: Native> + Send + Sync + 'static>() {
    fn check_value<T: AtomicValue>() {}
    fn check_cell<T: Send + Sync + Unpin + UnwindSafe + RefUnwindSafe + 'static>() {}
    check_value::<V>();
    check_cell::<Atomic<V>>();
}

fn exercise_word<T: Native>(mut cell: Atomic<Position<File, Byte, T>>) {
    type Point<T> = Position<File, Byte, T>;
    let origin = Point::<T>::ORIGIN;
    let one = Point::<T>::new(T::ONE);
    let min = Point::<T>::MIN;
    let max = Point::<T>::MAX;
    let step = Quantity::<Byte, T>::ONE;

    assert_cell_traits::<Point<T>>();
    assert_cell_traits::<Quantity<Byte, T>>();
    assert_eq!(cell.load(Relaxed), origin);
    cell.store(max, Release);
    assert_eq!(cell.fetch_min(min, AcqRel), max);
    assert_eq!(cell.fetch_max(one, Acquire), min);
    assert_eq!(cell.swap(origin, SeqCst), one);

    assert_eq!(
        cell.compare_exchange(one, max, Release, Relaxed),
        Err(origin)
    );

    assert_eq!(
        cell.compare_exchange_weak(one, max, SeqCst, Acquire),
        Err(origin)
    );

    assert_eq!(
        cell.compare_exchange(origin, one, AcqRel, Acquire),
        Ok(origin)
    );

    while let Err(observed) = cell.compare_exchange_weak(one, origin, AcqRel, Acquire) {
        assert_eq!(observed, one);
    }

    assert_eq!(cell.swap(one, Relaxed), origin);
    assert_eq!(cell.try_fetch_sub(step, Release, Relaxed), Ok(one));
    assert_eq!(cell.try_fetch_add(step, Relaxed, Relaxed), Ok(origin));
    assert_eq!(cell.try_update(AcqRel, Acquire, |_| None), Err(one));
    assert_eq!(cell.update(SeqCst, Acquire, |_| max), one);

    assert_eq!(cell.try_fetch_add(step, Relaxed, Relaxed), Err(max));
    assert_eq!(cell.saturating_fetch_add(step, AcqRel), max);
    assert_eq!(cell.wrapping_fetch_add(step, SeqCst), max);
    assert_eq!(cell.try_fetch_sub(step, Relaxed, Relaxed), Err(min));
    assert_eq!(cell.saturating_fetch_sub(step, Release), min);
    assert_eq!(cell.wrapping_fetch_sub(step, Acquire), min);
    cell.saturating_add(step, Relaxed);
    assert_eq!(cell.load(Relaxed), max);
    cell.wrapping_add(step, Relaxed);
    assert_eq!(cell.load(Relaxed), min);
    cell.saturating_sub(step, SeqCst);
    assert_eq!(cell.load(Relaxed), min);
    cell.wrapping_sub(step, SeqCst);
    assert_eq!(cell.load(Relaxed), max);

    assert_eq!(cell.with_mut(|x| std::mem::replace(x, one)), max);
    assert_eq!(cell.into_inner(), one);
    let from_value: Atomic<_> = Atomic::from(step);
    assert_eq!(from_value.into_inner(), step);
    assert_eq!(Atomic::<Point<T>>::default().into_inner(), origin);
}

macro_rules! native_word {
    ($name:ident, $width:literal, $word:ty, $native:ident) => {
        #[cfg(target_has_atomic = $width)]
        #[test]
        fn $name() {
            type Cell = Atomic<Position<File, Byte, $word>>;
            type NativeCell = std::sync::atomic::$native;

            assert_eq!(size_of::<Cell>(), size_of::<NativeCell>());
            assert_eq!(align_of::<Cell>(), align_of::<NativeCell>());
            let cell = const { sety::atomic!(Position::<File, Byte, $word>::ORIGIN) };
            exercise_word(cell);
        }
    };
}

native_word!(signed_8, "8", i8, AtomicI8);
native_word!(unsigned_8, "8", u8, AtomicU8);
native_word!(signed_16, "16", i16, AtomicI16);
native_word!(unsigned_16, "16", u16, AtomicU16);
native_word!(signed_32, "32", i32, AtomicI32);
native_word!(unsigned_32, "32", u32, AtomicU32);
native_word!(signed_64, "64", i64, AtomicI64);
native_word!(unsigned_64, "64", u64, AtomicU64);
native_word!(signed_pointer, "ptr", isize, AtomicIsize);
native_word!(unsigned_pointer, "ptr", usize, AtomicUsize);

#[cfg(target_has_atomic = "32")]
mod operations {
    use super::*;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    type Offset = Position<File, Byte, i32>;
    type Bytes = Quantity<Byte, i32>;
    static TOTAL: Atomic<Bytes> = sety::atomic!(Quantity::new(3));

    #[test]
    fn initializer_infers_the_type_and_evaluates_once() {
        assert_eq!(TOTAL.load(Relaxed).raw(), 3);
        let mut calls = 0;

        let cell = sety::atomic!({
            calls += 1;
            Offset::new(7)
        });

        assert_eq!(calls, 1);
        assert_eq!(cell.into_inner().raw(), 7);
    }

    #[test]
    fn arithmetic_only_decodes_returned_values() {
        use std::sync::atomic::AtomicU32;

        static DECODES: AtomicU32 = AtomicU32::new(0);

        #[derive(Clone, Copy)]
        struct Cursor(Offset);

        impl sety::value::Value for Cursor {
            type Core = Offset;

            fn into_core(self) -> Offset {
                self.0
            }

            fn from_core(value: Offset) -> Self {
                DECODES.fetch_add(1, Relaxed);
                Self(value)
            }
        }

        impl Affine for Cursor {
            type Delta = Bytes;
            type Unit = Byte;
        }

        let cell = Atomic::new(Cursor(Offset::MAX));
        cell.saturating_add(Bytes::ONE, Release);
        cell.wrapping_sub(Bytes::ONE, Relaxed);
        assert_eq!(DECODES.load(Relaxed), 0);

        let Ok(old) = cell.try_fetch_add(Bytes::ONE, AcqRel, Acquire) else {
            panic!("increment should fit");
        };

        assert_eq!(old.0.raw(), i32::MAX - 1);
        assert_eq!(DECODES.load(Relaxed), 1);

        assert_eq!(
            cell.saturating_fetch_add(Bytes::ONE, Release).0,
            Offset::MAX
        );

        assert_eq!(DECODES.load(Relaxed), 2);
        assert!(cell.try_fetch_add(Bytes::ONE, Relaxed, Relaxed).is_err());
        assert_eq!(DECODES.load(Relaxed), 3);
    }

    #[test]
    fn exclusive_edit_commits_on_return() {
        let mut cell = Atomic::new(Offset::new(1));

        assert!(
            catch_unwind(AssertUnwindSafe(|| cell.with_mut(|x| {
                *x = Offset::new(9);
                panic!()
            })))
            .is_err()
        );

        assert_eq!(cell.load(Relaxed).raw(), 1);
        cell.with_mut(|x| *x = Offset::new(2));
        assert_eq!(cell.into_inner().raw(), 2);
    }

    #[test]
    fn policies_and_orderings() {
        for set in [Relaxed, Acquire, Release, AcqRel, SeqCst] {
            for fetch in [Relaxed, Acquire, SeqCst] {
                let cell = Atomic::new(Offset::new(i32::MAX));
                let step = Bytes::new(1);

                assert_eq!(
                    cell.try_fetch_add(step, set, fetch).unwrap_err().raw(),
                    i32::MAX
                );

                assert_eq!(cell.saturating_fetch_add(step, set).raw(), i32::MAX);
                assert_eq!(cell.wrapping_fetch_add(step, set).raw(), i32::MAX);

                assert_eq!(
                    cell.try_fetch_sub(step, set, fetch).unwrap_err().raw(),
                    i32::MIN
                );

                assert_eq!(cell.saturating_fetch_sub(step, set).raw(), i32::MIN);
                assert_eq!(cell.wrapping_fetch_sub(step, set).raw(), i32::MIN);
                assert_eq!(cell.fetch_min(Offset::new(0), set).raw(), i32::MAX);
                assert_eq!(cell.fetch_max(Offset::new(5), set).raw(), 0);
                assert_eq!(cell.swap(Offset::new(2), set).raw(), 5);

                assert_eq!(
                    cell.compare_exchange(Offset::new(2), Offset::new(9), set, fetch)
                        .unwrap()
                        .raw(),
                    2
                );

                let previous = cell
                    .try_update(set, fetch, |x| {
                        if x.raw() == 9 {
                            cell.store(Offset::new(17), Relaxed);
                        }

                        Some(Offset::new(x.raw() + 1))
                    })
                    .unwrap();

                assert_eq!(previous.raw(), 17);
                assert_eq!(cell.load(fetch).raw(), 18);
            }
        }
    }

    #[test]
    fn invalid_orderings_panic_before_refusal() {
        let cell = Atomic::new(Bytes::new(i32::MAX));

        let callbacks = Atomic::new(Bytes::ZERO);

        for order in [Release, AcqRel] {
            assert!(catch_unwind(|| cell.load(order)).is_err());
            assert!(catch_unwind(|| cell.try_fetch_add(Bytes::new(1), Relaxed, order)).is_err());

            assert!(
                catch_unwind(|| cell.try_update(Relaxed, order, |_| {
                    callbacks.wrapping_add(Bytes::ONE, Relaxed);
                    None
                }))
                .is_err()
            );

            assert!(
                catch_unwind(|| cell.update(Relaxed, order, |value| {
                    callbacks.wrapping_add(Bytes::ONE, Relaxed);
                    value
                }))
                .is_err()
            );

            assert!(catch_unwind(|| cell.try_fetch_sub(Bytes::new(-1), Relaxed, order)).is_err());

            assert!(
                catch_unwind(|| cell.compare_exchange_weak(
                    Bytes::new(0),
                    Bytes::new(2),
                    Relaxed,
                    order
                ))
                .is_err()
            );

            assert!(
                catch_unwind(|| cell.compare_exchange(
                    Bytes::new(0),
                    Bytes::new(2),
                    Relaxed,
                    order
                ))
                .is_err()
            );
        }

        for order in [Acquire, AcqRel] {
            assert!(catch_unwind(|| cell.store(Bytes::new(0), order)).is_err());
        }

        assert_eq!(callbacks.load(Relaxed), Bytes::ZERO);
        assert_eq!(cell.load(Relaxed).raw(), i32::MAX);
    }

    // Let the test harness capture the panic locations in an isolated process.
    // Installing a process-wide panic hook would also intercept concurrent
    // tests.
    #[cfg(not(miri))]
    #[test]
    fn invalid_orderings_report_the_call_site() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "operations::invalid_orderings_panic_before_refusal",
                "--nocapture",
            ])
            .env("RUST_BACKTRACE", "0")
            .output()
            .unwrap();

        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{stderr}");

        let locations = stderr
            .lines()
            .filter(|line| line.contains("panicked at "))
            .collect::<Vec<_>>();

        assert!(!locations.is_empty(), "missing panic diagnostics: {stderr}");

        for location in locations {
            assert!(location.contains(file!()), "{location}");
        }
    }

    #[test]
    fn retry_can_refuse_the_new_observation() {
        let cell = Atomic::new(Bytes::new(10));

        let result = cell.try_update(AcqRel, Acquire, |value| {
            if value.raw() == 10 {
                cell.store(Bytes::new(20), Release);
                Some(Bytes::new(11))
            } else {
                None
            }
        });

        assert_eq!(result, Err(Bytes::new(20)));
        assert_eq!(cell.load(Acquire), Bytes::new(20));

        let previous = cell.update(AcqRel, Acquire, |value| {
            if value.raw() == 20 {
                cell.store(Bytes::new(30), Release);
            }

            Bytes::new(value.raw() + 1)
        });

        assert_eq!(previous, Bytes::new(30));
        assert_eq!(cell.load(Acquire), Bytes::new(31));
    }

    #[test]
    fn concurrent_near_limit() {
        let start = i32::MAX - if cfg!(miri) { 8 } else { 1000 };
        let writers = if cfg!(miri) { 2 } else { 8 };
        let cell = Atomic::new(Bytes::new(start));

        let mut previous = std::thread::scope(|scope| {
            let writers: Vec<_> = (0..writers)
                .map(|_| {
                    scope.spawn(|| {
                        let mut values = Vec::new();

                        loop {
                            match cell.try_fetch_add(Bytes::new(1), AcqRel, Acquire) {
                                Ok(value) => values.push(value.raw()),
                                Err(value) => {
                                    assert_eq!(value.raw(), i32::MAX);
                                    return values;
                                }
                            }
                        }
                    })
                })
                .collect();

            writers
                .into_iter()
                .flat_map(|w| w.join().unwrap())
                .collect::<Vec<_>>()
        });

        previous.sort_unstable();
        assert!(previous.into_iter().eq(start..i32::MAX));
    }

    #[test]
    fn nominal_delta_with_operators_disabled() {
        #[sety::quantity(unit = Byte, ops = none)]
        struct Size(u32);

        #[sety::position(frame = Self, delta = Size, ops = none)]
        struct Cursor(u32);

        static POSITION: Atomic<Cursor> = sety::atomic!(Cursor::new(2));

        let old = POSITION
            .try_fetch_add(Size::new(3), Release, Relaxed)
            .unwrap();

        assert_eq!(old.raw(), 2);
        assert_eq!(POSITION.load(Acquire).raw(), 5);
    }
}
