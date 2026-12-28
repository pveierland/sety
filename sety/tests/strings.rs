#![forbid(unsafe_code)]
#![deny(unused_qualifications)]

#[sety::text]
pub struct Text(str);

#[sety::byte_string]
pub struct Bytes([u8]);

#[derive(PartialEq, Debug)]
pub struct Empty(String);

pub fn require_text(value: &str) -> Result<(), Empty> {
    if value.is_empty() {
        Err(Empty("empty".into()))
    } else {
        Ok(())
    }
}

#[sety::text(validate = self::require_text, validate_error = self::Empty)]
pub struct Word(str);

struct Width<const N: usize>;

impl<const N: usize> sety::Validate<[u8]> for Width<N> {
    type Error = sety::Error;

    fn validate(raw: &[u8]) -> Result<(), Self::Error> {
        if raw.len() == N {
            Ok(())
        } else {
            Err(sety::Error::InvalidValue)
        }
    }
}

#[sety::byte_string(validate_as = Width<3>)]
struct Code([u8]);

#[test]
fn transparent_standalone_views() {
    const S: &Text = Text::from_str("λ");
    const B: &Bytes = Bytes::from_bytes(b"\xff");
    let count: sety::Quantity<sety::unit::Byte, usize> = S.byte_count();
    assert_eq!(count.raw(), 2);
    assert_eq!(B.as_bytes(), [255]);
    fn reflexive(_: impl AsRef<Text>) {}
    reflexive(S);
    assert!(Word::try_from_str("").err() == Some(Empty("empty".into())));

    for input in ["", "ascii", "λ字"] {
        let raw = input.as_bytes();

        for i in 0..=raw.len() {
            let bytes = &raw[i..];
            let x = Bytes::from_bytes(bytes);
            assert!(core::ptr::eq(x.as_bytes(), bytes));
            assert_eq!(x.is_empty(), bytes.is_empty());
            assert_eq!(Code::try_from_bytes(bytes).is_ok(), bytes.len() == 3);

            if let Some(s) = input.get(i..) {
                assert!(core::ptr::eq(Text::from_str(s).as_str(), s));

                if !s.is_empty() {
                    assert!(core::ptr::eq(Word::try_from_str(s).unwrap().as_str(), s));
                }
            }
        }
    }
}

#[cfg(feature = "alloc")]
mod owned {
    use sety as units;
    use sety::value::ByteString;
    use std::{
        borrow::Cow,
        cell::Cell,
        collections::{BTreeMap, HashMap},
    };

    #[units::text(crate_path = units)]
    pub struct Name<T: ?Sized = String>(T);

    #[units::byte_string(view=DataRef,crate_path = units)]
    pub struct Data(Vec<u8>);

    #[units::text(view = LabelRef, validate = super::require_text, validate_error = super::Empty, crate_path=units)]
    pub struct Label(String);

    #[sety::byte_string(validate_as=Self)]
    pub struct Record<S: ?Sized = Vec<u8>>(S);

    thread_local!(static CALLS:Cell<u32>=const{Cell::new(0)});

    impl sety::Validate<[u8]> for Record {
        type Error = sety::Error;

        fn validate(raw: &[u8]) -> Result<(), Self::Error> {
            CALLS.with(|c| c.set(c.get() + 1));

            if raw.first() == Some(&255) {
                Ok(())
            } else {
                Err(sety::Error::InvalidValue)
            }
        }
    }

    mod check {
        pub type Error = crate::Empty;
        pub use super::super::require_text as validate;
    }

    #[sety::text(validate_with=check,traits=explicit)]
    pub struct Message<A: ?Sized = String>(A);

    #[test]
    fn typed_lookup_across_storage() {
        type View = Name<str>;
        let mut tree = BTreeMap::new();
        let owner = Name::new(String::from("ok"));
        tree.insert(owner.clone(), 1);
        let alt = Name::<Box<str>>::from_storage("ok".into());
        assert_eq!(tree.get(alt.as_view()), Some(&1));
        let mut map = HashMap::new();
        map.insert(owner, 1);
        assert_eq!(map.get(View::from_str("ok")), Some(&1));
        let copy: Name = alt.as_view().to_owned();
        assert!(copy.as_view() == alt.as_view());
        let raw = vec![0xff, 1];
        let ptr = raw.as_ptr();
        let bytes = Data::new(raw);
        let view: &DataRef = &bytes;
        assert_eq!(view.as_bytes(), [0xff, 1]);
        let moved = bytes.into_storage();
        assert_eq!(moved.as_ptr(), ptr);
        assert!(Label::try_new(String::new()).is_err());

        assert_eq!(
            LabelRef::try_from_str("a").unwrap().to_owned().as_str(),
            "a"
        );

        let msg = Message::try_new("body".into()).unwrap();
        assert_eq!(msg.as_str(), "body");
        assert!(Message::<str>::try_from_str("").is_err());
    }

    #[test]
    fn check_only_on_entry() {
        type V = Record<[u8]>;

        fn domain<T: ?Sized + ByteString<Domain = Record, View = V>>(v: &T) -> &V {
            v.as_view()
        }

        struct Handle<'a>(&'a [u8], &'a Cell<u32>);

        impl AsRef<[u8]> for Handle<'_> {
            fn as_ref(&self) -> &[u8] {
                self.1.set(self.1.get() + 1);
                self.0
            }
        }

        impl Handle<'_> {
            #[expect(
                dead_code,
                reason = "Generated projections must ignore this inherent method"
            )]
            fn as_ref(&self) -> &[u8] {
                panic!()
            }
        }

        let reads = Cell::new(0);
        let rec = Record::try_from_storage(Handle(&[255, 42], &reads)).unwrap();
        assert_eq!(reads.get(), 1);
        let view = domain(&rec);
        let mut copy: Record = view.to_owned();
        let mut cow: Cow<'_, V> = Cow::Borrowed(view);
        assert!(cow.to_mut() == &copy);
        copy.clone_from(&cow.to_mut().clone());
        view.clone_into(&mut copy);
        assert_eq!(copy.as_bytes(), [255, 42]);
        assert_eq!(CALLS.get(), 1);
        assert!(Record::try_new(vec![]).is_err());
        assert!(V::try_from_bytes(b"bad").is_err());
        let addr = copy.as_bytes().as_ptr();
        let bytes = Record::try_new(copy.into_storage()).unwrap();
        assert_eq!(bytes.as_storage().as_ptr(), addr);
        assert_eq!(CALLS.get(), 4);
    }
}
