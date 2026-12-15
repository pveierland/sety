#![cfg(feature = "alloc")]

use std::hash::{DefaultHasher, Hash, Hasher};

use sety::{
    Error, Frame, Position, UnsignedInt,
    index::{IndexTable, TableError},
    unit::{Bit, Byte},
    value::IntPosition,
};

struct File;

impl Frame for File {
    type Base = Bit;
}

type Offset = Position<File, Byte, u8>;

fn hash(value: impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

#[test]
fn table_traits_use_the_entries() {
    fn check<I: IntPosition<Scalar: UnsignedInt>>() {
        struct NoDefault;
        let empty = IndexTable::<I, NoDefault>::default();
        assert!(empty.is_empty());

        fn requires_eq<T: Eq>() {}
        requires_eq::<IndexTable<I, String>>();

        let original =
            IndexTable::<I, _>::try_from_vec(vec![String::from("a"), String::from("b")]).unwrap();

        let mut copy = original.clone();
        assert_eq!(copy, original);
        assert_eq!(hash(&copy), hash(original.as_slice()));
        copy.as_mut_slice().swap(0, 1);
        assert_ne!(copy, original);
        assert_eq!(original.as_slice(), ["a", "b"]);

        let mut target = IndexTable::default();
        target.clone_from(&original);
        assert_eq!(target, original);
        assert_eq!(target.into_vec(), ["a", "b"]);
    }

    check::<Offset>();
}

#[test]
fn table_error_converts_without_an_entry_bound() {
    struct Entry;

    fn bind(entries: Vec<Entry>) -> Result<IndexTable<Offset, Entry>, Error> {
        let result: Result<_, TableError<_>> = IndexTable::try_from_vec(entries);
        Ok(result?)
    }

    assert!(matches!(
        bind((0..256).map(|_| Entry).collect()),
        Err(Error::Overflow)
    ));
}
