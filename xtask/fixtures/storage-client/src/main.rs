//! Downstream storage integrations with no library-side backend dependency.
#![forbid(unsafe_code)]
#![deny(missing_docs)]

use bstr::{BString, ByteSlice};
use bytes::Bytes;
use bytestring::ByteString;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering::Relaxed},
};

static CHECKS: AtomicUsize = AtomicUsize::new(0);

fn check(raw: &[u8]) -> Result<(), measured::Error> {
    CHECKS.fetch_add(1, Relaxed);

    if raw.contains(&0) {
        Err(measured::Error::InvalidValue)
    } else {
        Ok(())
    }
}

/// A key in a byte-oriented namespace.
#[measured::byte_string(validate = self::check, crate_path = measured)]
pub struct Key<S: ?Sized = Vec<u8>>(S);

/// UTF-8 header content.
#[measured::text(crate_path = measured)]
pub struct Header<S: ?Sized = String>(S);

/// A compact body backed by a shared buffer.
#[measured::byte_string(view = BodyRef, crate_path = measured)]
pub struct Body(Bytes);

/// A key borrowed from a domain of byte strings.
pub type KeyRef = Key<[u8]>;

fn read_key(x: impl AsRef<KeyRef>) -> usize {
    x.as_ref().byte_count().raw()
}

// A four-byte key borrowed from a large input can keep the entire input
// alive. Use the storage owner's lifetime to distinguish sharing from copying.
fn retained_backing() {
    struct Backing {
        data: Vec<u8>,
        _lifetime: Arc<()>,
    }

    impl AsRef<[u8]> for Backing {
        fn as_ref(&self) -> &[u8] {
            &self.data
        }
    }

    let alive = Arc::new(());

    let owner = Backing {
        data: vec![0xff; 1 << 20],
        _lifetime: alive.clone(),
    };

    let raw = owner.data[8..12].as_ptr();
    let input = Bytes::from_owner(owner);
    let count = CHECKS.load(Relaxed);
    let field = Key::try_from_storage(input.slice(8..12)).unwrap();
    drop(input);

    let shared = field.clone();
    let compact: Key = shared.as_view().to_owned();
    assert_eq!(shared.as_bytes().as_ptr(), raw);
    assert_ne!(compact.as_bytes().as_ptr(), raw);
    assert_eq!(compact.as_bytes(), shared.as_bytes());
    drop(field);
    assert_eq!(Arc::strong_count(&alive), 2);
    drop(shared);
    assert_eq!(Arc::strong_count(&alive), 1);
    assert_eq!(compact.as_bytes(), &[0xff; 4]);
    assert_eq!(CHECKS.load(Relaxed), count + 1);

    let input = Arc::<[u8]>::from(compact.into_storage());
    let shared = Key::try_from_storage(input.clone()).unwrap();
    let key = KeyRef::try_from_bytes(input.as_ref()).unwrap();
    let mut entries = std::collections::HashMap::new();
    entries.insert(shared, 5u32);

    for _ in 0..100 {
        assert_eq!(entries.get(key), Some(&5));
    }

    assert_eq!(Arc::strong_count(&input), 2);
    assert_eq!(CHECKS.load(Relaxed), count + 3);
    assert!(KeyRef::try_from_bytes(&[0]).is_err());
    assert_eq!(CHECKS.load(Relaxed), count + 4);
}

fn main() {
    retained_backing();
    let message = Bytes::from_static(b"header:\xffdata\0");
    let raw = message.slice(7..12);
    let header = ByteString::try_from(message.slice(..6)).unwrap();
    let text = Header::from_storage(header);
    assert_eq!(text.as_str().as_ptr(), message.as_ptr());
    assert_eq!(text.as_str(), "header");
    let body = Body::new(raw.clone());
    assert_eq!(body.as_bytes().as_ptr(), raw.as_ptr());
    let key = Key::try_from_storage(body.into_storage()).unwrap();
    let alt = Key::try_from_storage(BString::from(raw.as_ref())).unwrap();
    assert_eq!(read_key(&alt), read_key(key.as_view()));
    assert_eq!(alt.as_bytes().as_bstr(), key.as_bytes().as_bstr());
    let mut index = std::collections::BTreeMap::new();
    index.insert(key, 3);
    assert_eq!(index.get(alt.as_view()), Some(&3));
    let copy: Key = alt.as_view().to_owned();
    assert_ne!(copy.as_bytes().as_ptr(), alt.as_bytes().as_ptr());
    assert_eq!(copy.as_bytes(), raw.as_ref());
    assert!(Key::try_from_storage(message).is_err());
    assert!(ByteString::try_from(raw).is_err());
}
