#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{
    convert::{self, ConvertExt},
    unit::{Bit, Byte, Kibi},
    *,
};

struct File;

impl Frame for File {
    type Base = Bit;
}

struct Region;

impl Frame for Region {
    type Base = Bit;
}

type Bytes<T> = Quantity<Byte, T>;
type Pages<T> = Quantity<Kibi<Byte>, T>;
type Offset<T> = Position<File, Byte, T>;
type BytesRange<T> = CoreSpan<File, Byte, T>;
type PageRange<T> = CoreSpan<File, Kibi<Byte>, T>;

const _: () = convert::assert_total::<Pages<u16>, Bytes<u32>>();
const _: () = convert::assert_total_round::<Bytes<u16>, Pages<u8>>();
const LIMIT: Pages<u8> = const_convert!(Bytes::<u16>::MAX => Pages<u8>,total_round(Rounding::Ceil));
const WHOLE: Bytes<u32> = const_convert!(LIMIT=>Bytes<u32>,total);

#[cfg(sety_nightly)]
const _: () = {
    let result: Pages<u8> = convert::total_round(Bytes::<u16>::MAX, Rounding::Ceil);
    assert!(result.raw() == 64);
    let x: Bytes<u32> = result.total_into();
    assert!(x.raw() == 65536);
};

#[test]
fn conversions() {
    assert_eq!(LIMIT.raw(), 64);
    assert_eq!(WHOLE.raw(), 65536);
    assert_eq!(WHOLE.try_exact_into::<Pages<u8>>(), Ok(LIMIT));
    assert_eq!(Bytes::new(-1i8).checked_split::<Kibi<Byte>>(), None);
    let (q, r) = Bytes::new(-1i16).checked_split::<Kibi<Byte>>().unwrap();
    assert_eq!((q.raw(), r.raw()), (-1, 1023));

    assert_eq!(
        Bytes::new(-1i16)
            .saturating_round_into::<Pages<u8>>(Rounding::Floor)
            .raw(),
        0
    );

    for n in 0..=u16::MAX {
        let x = Bytes::new(n);
        let (pages, tail) = x.split::<Kibi<Byte>>();
        assert_eq!((pages.raw(), tail.raw()), (n / 1024, n % 1024));

        assert_eq!(
            x.total_round_into::<Pages<u8>>(Rounding::Ceil).raw(),
            n.div_ceil(1024) as u8
        );
    }
}

fn range(a: i32, b: i32) -> BytesRange<i32> {
    BytesRange::try_new(Offset::new(a)..Offset::new(b)).unwrap()
}

#[test]
fn endpoint_priority() {
    assert_eq!(
        range(-1024, 1).try_exact_into::<PageRange<u8>>(),
        Err(Error::Inexact)
    );

    assert_eq!(
        range(-1023, -1).try_inner_into::<PageRange<u8>>(),
        Err(Error::NoGridPoint)
    );

    assert_eq!(
        range(-1024, -1).try_inner_into::<PageRange<u8>>(),
        Err(Error::Overflow)
    );

    let cursor = range(-1, -1).try_outer_into::<PageRange<i8>>().unwrap();
    assert!(cursor.is_empty());
    assert_eq!(cursor.start().raw(), -1);
    let interval = range(-1, 1025);
    let relative = interval.try_relative_to::<Region>(Offset::new(1)).unwrap();
    assert_eq!(relative.start().raw(), -2);
    assert_eq!(relative.try_anchored_at(Offset::new(1)), Ok(interval));
}

#[test]
fn partitions() {
    let all = range(-7, 12);
    let mut chunks = all.checked_chunks(Bytes::new(4)).unwrap();
    assert_eq!(chunks.next_back(), Some(range(9, 12)));
    assert_eq!(chunks.nth(1), Some(range(-3, 1)));

    assert_eq!(
        chunks.clone().rev().collect::<Vec<_>>(),
        [range(5, 9), range(1, 5)]
    );

    assert_eq!(chunks.nth_back(1), Some(range(1, 5)));
    assert_eq!(chunks.next(), None);

    assert_eq!(
        all.difference(range(-3, 1)),
        Difference::Two(range(-7, -3), range(1, 12))
    );

    assert_eq!(all.difference(range(1, 1)), Difference::One(all));
    assert_eq!(all.intersection(range(12, 13)), Some(range(12, 12)));
    assert!(!all.overlaps(range(12, 13)));
    let huge = BytesRange::try_new(Offset::<i128>::MIN..Offset::<i128>::MAX).unwrap();
    assert_eq!(huge.len().raw(), u128::MAX);
    assert_eq!(huge.iter().size_hint(), (usize::MAX, None));

    assert_eq!(
        huge.iter().nth(usize::MAX).unwrap().raw(),
        i128::MIN + usize::MAX as i128
    );

    assert!(std::panic::catch_unwind(|| huge.iter().count()).is_err());
}

#[test]
fn approximate_scales_preserve_rounding_and_identity() {
    use sety::unit::{Kilo, Milli, Second};

    type Decimal = Kilo<Byte>;
    type Binary = Kibi<Byte>;
    let payload = f32::from_bits(0x7f80_0001);

    assert_eq!(
        Bytes::new(payload).approx_to::<Byte>().raw().to_bits(),
        payload.to_bits()
    );

    for value in [-0.0, 0.1, 19.0, f64::MIN_POSITIVE, f64::MAX] {
        let decimal = Offset::new(value).approx_to::<Decimal>();
        assert_eq!(decimal.raw().to_bits(), (value / 1000.0).to_bits());
        let x = Quantity::<Decimal, f64>::new(value);

        assert_eq!(
            x.approx_to::<Binary>().raw().to_bits(),
            (value * (125.0 / 128.0)).to_bits()
        );

        let rate = Rate::<Binary, Second, f64>::new(value);

        assert_eq!(
            rate.approx_to::<Byte, Milli<Second>>().raw().to_bits(),
            (value * (128.0 / 125.0)).to_bits()
        );
    }
}
