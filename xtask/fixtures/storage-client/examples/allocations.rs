//! Single-threaded allocation and validation controls for downstream storage.
#![deny(unsafe_code)]

use bstr::BString;
use bytes::Bytes;
use std::{
    collections::HashMap,
    hint::black_box,
    mem::{align_of, size_of},
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::Relaxed},
    },
};

// There is exactly one thread and no test harness inside measured intervals.
#[allow(unsafe_code)]
mod counter {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};

    #[global_allocator]
    static GLOBAL: Count = Count;

    static ALLOCATIONS: AtomicUsize = AtomicUsize::new(0);
    struct Count;

    // SAFETY: No allocation, formatting, or unwinding in the instrumentation.
    // System receives the original layout and pointer in each case.
    unsafe impl GlobalAlloc for Count {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            ALLOCATIONS.fetch_add(1, Relaxed);

            // SAFETY: The caller supplies a valid, nonzero layout.
            unsafe { System.alloc(layout) }
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            // SAFETY: Every allocation above comes from System.
            unsafe { System.dealloc(ptr, layout) }
        }
    }

    pub fn allocations() -> usize {
        ALLOCATIONS.load(Relaxed)
    }
}

static CHECKS: AtomicUsize = AtomicUsize::new(0);

fn validate(raw: &[u8]) -> Result<(), measured::Error> {
    CHECKS.fetch_add(1, Relaxed);

    if raw.contains(&0) {
        Err(measured::Error::InvalidValue)
    } else {
        Ok(())
    }
}

fn valid_text(text: &str) -> Result<(), measured::Error> {
    validate(text.as_bytes())
}

#[measured::byte_string(validate = validate, crate_path = measured)]
struct Key<S: ?Sized = Vec<u8>>(S);

#[measured::text(validate = valid_text, crate_path = measured)]
struct Label<S: ?Sized = String>(S);

struct Application(&'static [u8]);

impl AsRef<[u8]> for Application {
    fn as_ref(&self) -> &[u8] {
        self.0
    }
}

fn measured_cost<R>(allocations: usize, checks: usize, run: impl FnOnce() -> R) -> R {
    let before = (counter::allocations(), CHECKS.load(Relaxed));
    let result = black_box(run());
    let after = (counter::allocations(), CHECKS.load(Relaxed));

    assert_eq!(
        (after.0 - before.0, after.1 - before.1),
        (allocations, checks)
    );

    result
}

fn key<S: AsRef<[u8]>>(storage: S) {
    assert_eq!(size_of::<Key<S>>(), size_of::<S>());
    assert_eq!(align_of::<Key<S>>(), align_of::<S>());
    let ptr = storage.as_ref().as_ptr();
    let key = measured_cost(0, 1, || Key::try_from_storage(storage).unwrap());
    let view = measured_cost(0, 0, || key.as_view());
    assert_eq!(view.as_bytes().as_ptr(), ptr);
    let recovered = measured_cost(0, 0, || key.into_storage());
    assert_eq!(recovered.as_ref().as_ptr(), ptr);
}

fn label<S: AsRef<str>>(storage: S) {
    assert_eq!(size_of::<Label<S>>(), size_of::<S>());
    assert_eq!(align_of::<Label<S>>(), align_of::<S>());
    let ptr = storage.as_ref().as_ptr();
    let value = measured_cost(0, 1, || Label::try_from_storage(storage).unwrap());
    let view = measured_cost(0, 0, || value.as_view());
    assert_eq!(view.as_str().as_ptr(), ptr);
    let original = measured_cost(0, 0, || value.into_storage());
    assert_eq!(original.as_ref().as_ptr(), ptr);
}

fn main() {
    assert_eq!(size_of::<&Key<[u8]>>(), size_of::<&[u8]>());
    assert_eq!(size_of::<&Label<str>>(), size_of::<&str>());
    let bytes = black_box(&b"key\xff"[..]);
    key(bytes);
    key::<Vec<u8>>(bytes.into());
    key(Box::<[u8]>::from(bytes));
    key(Arc::<[u8]>::from(bytes));
    key(Bytes::copy_from_slice(bytes));
    key(BString::from(bytes));
    key(Application(bytes));
    label("key");
    label(String::from("key"));
    label(Arc::<str>::from("key"));
    let item = measured_cost(0, 1, || Key::try_from_bytes(bytes).unwrap());
    let copy: Key = measured_cost(1, 0, || item.to_owned());
    let mut map = HashMap::new();
    map.insert(copy, 42);

    measured_cost(0, 0, || {
        for _ in 0..100 {
            assert_eq!(map.get(black_box(item)), Some(&42));
        }
    });

    let bad = vec![0];
    measured_cost(0, 1, || assert!(Key::try_new(bad).is_err()));
    measured_cost(0, 1, || assert!(Label::try_from_str("no\0").is_err()));

    println!(
        "10 storage backends and 100 lookups passed. Attaching, borrowing, recovering and lookup each allocated zero times. One compact copy allocated once."
    );
}
