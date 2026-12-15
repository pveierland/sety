#![cfg_attr(sety_nightly, feature(const_trait_impl))]
#![cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use serde_json::{from_str, to_string};
use sety::{
    CoreSpanOf, Frame, Int, Position, Quantity, Rate,
    unit::{Bit, Byte},
};

struct File;

impl Frame for File {
    type Base = Bit;
}

type Offset<T> = Position<File, Byte, T>;
type Region<T> = CoreSpanOf<Offset<T>>;

#[test]
fn generic_codecs() {
    fn check<T: Int>(x: T) {
        let q = Quantity::<Byte, T>::new(x);
        let wire = to_string(&q).unwrap();
        assert_eq!(from_str::<Quantity<Byte, T>>(&wire).unwrap().raw(), x);
        let rate = Rate::<Byte, Bit, T>::new(x);
        assert_eq!(to_string(&rate).unwrap(), wire);
        assert_eq!(from_str::<Rate<Byte, Bit, T>>(&wire).unwrap().raw(), x);
        let region = Region::<T>::empty_at(Offset::new(x));
        let wire = to_string(&region).unwrap();
        assert_eq!(from_str::<Region<T>>(&wire).unwrap().end().raw(), x);
    }

    check(u128::MAX);
    check(i128::MIN);
    check(usize::MAX);
    assert_eq!(to_string(&Offset::new(1.25)).unwrap(), "1.25");
    assert!(from_str::<Offset<u8>>("256").is_err());
}

#[test]
fn span_structs() {
    for input in [r#"{"end":5,"unused":{},"start":2}"#, "[2,5]"] {
        let span = from_str::<Region<i8>>(input).unwrap();
        assert_eq!(to_string(&span).unwrap(), r#"{"start":2,"end":5}"#);
    }

    for input in [
        r#"{"start":2,"end":1}"#,
        r#"{"end":1}"#,
        r#"{"start":0,"start":0,"end":1}"#,
        r#"{"start":0,"end":1,"end":1}"#,
        "[2,1]",
        "[0,1,2]",
        "[1]",
        "[0,256]",
        "[0,true]",
    ] {
        assert!(from_str::<Region<i8>>(input).is_err(), "{input}");
    }
}

#[derive(Serialize, Deserialize)]
struct StartLen(#[serde(with = "sety::serde::start_len")] Region<i8>);

#[derive(Serialize, Deserialize)]
struct Ordinal(#[serde(with = "sety::serde::ordinal")] Offset<i8>);

#[derive(Serialize, Deserialize)]
struct Decimal(#[serde(with = "sety::serde::string")] Quantity<Byte, i128>);

#[derive(Serialize, Deserialize)]
struct Unsigned(#[serde(with = "sety::serde::string")] Quantity<Byte, u128>);

#[test]
fn length_and_ordinal() {
    let wire = r#"{"start":-128,"len":255}"#;
    let region = from_str::<StartLen>(wire).unwrap();
    assert_eq!(region.0.end().raw(), 127);
    assert_eq!(to_string(&region).unwrap(), wire);
    assert!(from_str::<StartLen>("[127,1]").is_err());
    assert!(from_str::<StartLen>("[1,-1]").is_err());
    assert!(from_str::<StartLen>(r#"{"start":0,"end":1}"#).is_err());
    assert_eq!(from_str::<Ordinal>("1").unwrap().0.raw(), 0);
    assert_eq!(to_string(&Ordinal(Offset::new(126))).unwrap(), "127");

    for invalid in ["0", "-1", "128"] {
        assert!(from_str::<Ordinal>(invalid).is_err())
    }

    for invalid in [-1, 127] {
        assert!(to_string(&Ordinal(Offset::new(invalid))).is_err())
    }
}

#[test]
fn canonical_strings() {
    for x in [i128::MIN, -1, 0, 1, i128::MAX] {
        let wire = format!("\"{x}\"");
        assert_eq!(from_str::<Decimal>(&wire).unwrap().0.raw(), x);
        assert_eq!(to_string(&Decimal(Quantity::new(x))).unwrap(), wire);
    }

    let max = format!("\"{}\"", u128::MAX);
    assert_eq!(from_str::<Unsigned>(&max).unwrap().0.raw(), u128::MAX);
    assert!(from_str::<Decimal>(&max).is_err());
    assert!(from_str::<Unsigned>("\"-1\"").is_err());

    for invalid in [
        "",
        "-0",
        "+1",
        "01",
        "-01",
        "1 ",
        " 1",
        "1.0",
        "1e1",
        "１２",
        "-",
        "--2",
        "340282366920938463463374607431768211456",
    ] {
        let wire = to_string(invalid).unwrap();
        assert!(from_str::<Decimal>(&wire).is_err(), "{invalid}");
        assert!(from_str::<Unsigned>(&wire).is_err(), "{invalid}");
    }

    assert!(from_str::<Decimal>("42").is_err());
}

mod nominal {
    use super::*;

    #[sety::quantity(unit = Byte)]
    struct Bytes(u64);

    #[sety::position(frame = Self, delta = Bytes)]
    struct Cursor(u64);

    impl Serialize for Cursor {
        fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
            sety::serde::string::serialize(self, s)
        }
    }

    impl<'de> Deserialize<'de> for Cursor {
        fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            sety::serde::string::deserialize(d)
        }
    }

    #[sety::span]
    #[derive(Serialize, Deserialize)]
    #[serde(transparent)]
    struct Selection(#[serde(with = "sety::serde::Endpoints::<Cursor>")] sety::Span<Cursor>);

    #[derive(Serialize, Deserialize)]
    struct Record(#[serde(with = "sety::serde::endpoints")] Selection);

    #[test]
    fn nominal_endpoints() {
        let wire = r#"{"start":"9007199254740993","end":"9007199254740994"}"#;
        let selection = from_str::<Selection>(wire).unwrap();
        assert_eq!(to_string(&selection).unwrap(), wire);
        let record = from_str::<Record>(wire).unwrap();
        assert_eq!(to_string(&record).unwrap(), wire);

        assert_eq!(
            to_string(&record.0.into_core()).unwrap(),
            r#"{"start":9007199254740993,"end":9007199254740994}"#
        );

        assert!(from_str::<Selection>(r#"["10","2"]"#).is_err());
    }
}
