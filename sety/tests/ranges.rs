#![forbid(unsafe_code)]
#![cfg_attr(sety_nightly, feature(const_trait_impl))]

use core::{
    mem::size_of,
    ops::{Bound, Range, RangeBounds},
    range::Range as CopyRange,
};
use sety::{
    CoreSpan, CoreSpanOf, Error, Frame, Position, Quantity, RangeExt, Span,
    unit::{Bit, Byte},
    value::{self, IntPosition, Value},
};

struct File;

impl Frame for File {
    type Base = Bit;
}

type Point<T> = Position<File, Byte, T>;
type Bytes<T> = Quantity<Byte, T>;

#[test]
fn every_signed_byte_pair_preserves_direction_and_distance() {
    let p = Point::<i8>::new;

    for a in i8::MIN..=i8::MAX {
        for b in i8::MIN..=i8::MAX {
            let bounds = p(a)..p(b);
            let copy = CopyRange::from(bounds.clone());
            let distance = u8::try_from(i16::from(b) - i16::from(a)).ok();
            assert_eq!(bounds.checked_len().map(Bytes::raw), distance);
            assert_eq!(copy.checked_len().map(Bytes::raw), distance);
            assert_eq!(copy.raw_range(), a..b);

            if let Some(n) = distance {
                let rebuilt = p(a).checked_range(Bytes::new(n)).unwrap();
                let span = Span::try_from(copy).unwrap();
                assert_eq!(rebuilt.raw_range(), a..b);
                assert_eq!(span.raw_range(), a..b);
                assert_eq!(bounds.relative_range(copy), Some(0..usize::from(n)));
                assert_eq!(span.relative_range(span), Some(0..usize::from(n)));
            } else {
                assert!(matches!(bounds.try_span(), Err(Error::Reversed)));
                assert_eq!(copy.try_to_usize_range(), Err(Error::Reversed));
                assert!(copy.relative_range(bounds).is_none());
            }
        }
    }
}

#[test]
fn full_signed_extent_and_checked_endpoint() {
    let start = Point::new(i128::MIN);
    let end = Point::new(i128::MAX);
    let extent = Bytes::new(u128::MAX);
    let r = start.checked_range(extent).unwrap();
    assert_eq!(r.raw_range(), i128::MIN..i128::MAX);
    assert_eq!(r.checked_len().unwrap().raw(), u128::MAX);
    assert_eq!(r.try_span().unwrap().len().raw(), u128::MAX);
    assert!(end.checked_range(Bytes::new(1)).is_none());

    let reversed = end..start;
    assert_eq!(reversed.raw_range().start, i128::MAX);
    assert!(reversed.checked_len().is_none());
    assert!(matches!(reversed.try_span(), Err(Error::Reversed)));
    let copy = CopyRange::from(reversed);
    assert!(copy.checked_len().is_none());
    assert!(matches!(Span::try_from(copy), Err(Error::Reversed)));
    assert!(matches!(CoreSpan::try_from(copy), Err(Error::Reversed)));

    let empty = end.checked_range(Bytes::new(0)).unwrap();
    assert_eq!(empty.checked_len().unwrap().raw(), 0);
    let cursor = empty.try_span().unwrap();
    assert!(cursor.is_empty());
    assert_eq!(cursor.raw_range(), i128::MAX..i128::MAX);
}

#[test]
fn validate_before_converting_or_visiting_positions() {
    let p = Point::<i128>::new;
    let reversed = p(i128::MAX)..p(i128::MIN);
    assert_eq!(reversed.try_to_usize_range(), Err(Error::Reversed));
    assert!(matches!(reversed.try_positions(), Err(Error::Reversed)));
    let copied = CopyRange::from(reversed);
    assert_eq!(copied.try_to_usize_range(), Err(Error::Reversed));
    assert!(matches!(copied.try_positions(), Err(Error::Reversed)));

    let ordered = p(0)..p(4);
    assert_eq!(ordered.try_to_usize_range(), Ok(0..4));
    let mut positions: sety::span::Iter<Point<i128>> = ordered.try_positions().unwrap();
    let copied = CopyRange::from(ordered);
    assert_eq!(copied.try_to_usize_range(), Ok(0..4));
    assert_eq!(positions.next().unwrap().raw(), 0);
    assert_eq!(positions.next_back().unwrap().raw(), 3);
    assert_eq!(positions.size_hint(), (2, Some(2)));
    assert_eq!(positions.clone().last().unwrap().raw(), 2);
    assert_eq!(positions.count(), 2);
    assert_eq!(copied.try_positions().unwrap().count(), 4);

    let empty = CopyRange::from(p(i128::MIN)..p(i128::MIN));
    assert_eq!(empty.try_to_usize_range(), Err(Error::Overflow));
    assert!(empty.try_positions().unwrap().next_back().is_none());
}

#[test]
fn traversal_uses_the_full_coordinate_width() {
    let r = Point::new(i128::MIN)..Point::new(i128::MAX);
    assert_eq!(r.try_to_usize_range(), Err(Error::Overflow));
    let mut iter = r.try_positions().unwrap();

    if usize::BITS < 128 {
        assert_eq!(iter.size_hint(), (usize::MAX, None));
        assert!(std::panic::catch_unwind(|| iter.clone().count()).is_err());
        let mut skipped = iter.clone();

        assert_eq!(
            skipped.nth(usize::MAX).unwrap().raw(),
            i128::MIN + usize::MAX as i128
        );

        assert_eq!(
            skipped.nth_back(usize::MAX).unwrap().raw(),
            i128::MAX - 1 - usize::MAX as i128
        );
    }

    assert_eq!(iter.next_back().unwrap().raw(), i128::MAX - 1);
    assert_eq!(iter.next().unwrap().raw(), i128::MIN);

    let mut offsets = CopyRange::from(Offset(!-2)..Offset(!3))
        .try_positions()
        .unwrap();

    assert_eq!(offsets.len(), 5);
    assert_eq!(offsets.nth(1).unwrap().0, !-1);
    assert_eq!(offsets.nth_back(1).unwrap().0, !1);
    assert_eq!(offsets.len(), 1);
    assert_eq!(offsets.next().unwrap().0, !0);
    assert!(offsets.next_back().is_none());
    assert!(offsets.next().is_none());
}

#[test]
fn standard_ranges_and_borrowed_core_bounds() {
    let r = Point::new(12u16)..Point::new(34);
    let h = CoreSpan::try_from(r.clone()).unwrap();
    assert!(matches!(h.start_bound(), Bound::Included(p) if p.raw() == 12));
    assert!(matches!(h.end_bound(), Bound::Excluded(p) if p.raw() == 34));
    let copied = CopyRange::from(h);
    assert_eq!(copied.checked_len().unwrap().raw(), 22);
    assert_eq!(copied.raw_range(), r.raw_range());
    assert_eq!(CoreSpan::try_from(copied).unwrap().to_usize_range(), 12..34);
    assert_eq!(Range::from(h).raw_range(), r.raw_range());

    let span = Span::try_from(r).unwrap();
    assert_eq!(span.to_usize_range(), 12..34);
    assert_eq!(span.try_to_usize_range(), Ok(12..34));
    assert_eq!(span.position_range().raw_range(), h.raw_range());
    assert_eq!(copied.try_span().unwrap().raw_range(), h.raw_range());
    let converted: CopyRange<Point<u16>> = span.into();

    assert_eq!(
        Range::from(Span::try_from(converted).unwrap()).raw_range(),
        h.raw_range()
    );
}

#[test]
fn relative_ranges_validate_both_inputs() {
    let p = Point::<i32>::new;
    let parent = p(-3)..p(7);
    let child = CopyRange::from(p(-1)..p(4));
    assert_eq!(parent.relative_range(child), Some(2..7));
    let copy = CopyRange::from(parent);
    assert_eq!(copy.relative_range(child.try_span().unwrap()), Some(2..7));
    assert_eq!(copy.relative_range(p(7)..p(7)), Some(10..10));
    assert_eq!(copy.relative_range(p(5)..p(4)), None);
    assert_eq!(copy.relative_range(p(5)..p(8)), None);
    assert_eq!((p(7)..p(-3)).relative_range(child), None);
}

#[test]
fn local_offsets_only_need_the_distance_to_fit() {
    let origin = i128::MIN;
    let point = |x| Point::new(origin + x);
    let span = |a, b| Span::try_new(point(a)..point(b)).unwrap();
    let parent = Span::try_new(point(0)..Point::new(i128::MAX)).unwrap();
    let child = span(3, 7);
    assert_eq!(parent.try_to_usize_range(), Err(Error::Overflow));
    assert_eq!(parent.relative_range(child), Some(3..7));
    assert_eq!(parent.relative_range(child.into_core()), Some(3..7));
    assert_eq!(parent.into_core().relative_range(child), Some(3..7));
    assert_eq!(child.relative_range(parent), None);
    assert_eq!(parent.relative_range(span(0, 0)), Some(0..0));
    assert_eq!(child.relative_range(span(7, 7)), Some(4..4));
    assert!(!child.overlaps(span(4, 4)));
    assert!(!child.overlaps(span(7, 9)));

    let top = u128::MAX;
    let high = Span::try_new(Point::new(top - 20)..Point::new(top)).unwrap();
    let tail = Span::try_new(Point::new(top - 1)..Point::new(top)).unwrap();
    assert_eq!(high.relative_range(tail), Some(19..20));

    if usize::BITS < 128 {
        assert_eq!(parent.relative_range(parent), None);
        assert_eq!(high.try_to_usize_range(), Err(Error::Overflow));
    }
}

// The nominal type deliberately has a different layout and encoding from its
// core.
#[derive(Clone, Copy)]
#[repr(align(16))]
struct Offset(i8);

impl Value for Offset {
    type Core = Point<i8>;

    fn into_core(self) -> Self::Core {
        Point::new(!self.0)
    }

    fn from_core(x: Self::Core) -> Self {
        Self(!x.raw())
    }
}

impl value::Affine for Offset {
    type Delta = Bytes<i8>;
    type Unit = Byte;
}

impl value::Position for Offset {
    type Frame = File;

    const ORIGIN: Self = Self(!0);
}

impl IntPosition for Offset {
    const MAX: Self = Self(!i8::MAX);
    const MIN: Self = Self(!i8::MIN);
}

#[derive(Clone, Copy)]
struct Record(Span<Offset>);

impl Value for Record {
    type Core = CoreSpanOf<Offset>;

    fn into_core(self) -> Self::Core {
        self.0.into_core()
    }

    fn from_core(x: Self::Core) -> Self {
        Self(Span::from_core(x))
    }
}

impl value::Span for Record {
    type Position = Offset;
}

const fn roundtrip<P: IntPosition>(h: Span<P>) -> Span<P> {
    let core: CoreSpanOf<P> = h.into_core();
    Span::from_core(core.into_core())
}

#[test]
fn handwritten_bridge_and_named_child_preserve_the_position() {
    let interval = (Offset::MIN..Offset::MAX).try_span().unwrap();
    let parent: Span<Offset> = roundtrip(interval);
    assert_eq!(size_of::<Span<Offset>>(), 2);
    assert_eq!(parent.start().0, !i8::MIN);
    assert_eq!(parent.end().0, !i8::MAX);
    assert_eq!(parent.len().raw(), u8::MAX);
    let child = Record(Span::try_new(Offset(!1)..Offset(!3)).unwrap());
    assert!(parent.contains_span(child));
    assert!(parent.overlaps(child));
    assert_eq!(parent.relative_range(child), Some(129..131));
    let r: CopyRange<Offset> = child.0.into();
    assert_eq!(r.raw_range(), 1..3);
    assert_eq!(r.try_span().unwrap().raw_range(), 1..3);
}

#[cfg(feature = "zerocopy-0_8")]
#[test]
fn ordered_bytes_do_not_require_nominal_layout_traits() {
    use zerocopy::IntoBytes;
    let span = Span::try_new(Offset(!1)..Offset(!3)).unwrap();
    assert_eq!(span.as_bytes(), &[1, 3]);
}

#[cfg(feature = "serde")]
#[test]
fn default_codecs_need_only_the_core_coordinates() {
    use serde_json::{from_str, to_string};

    fn roundtrip<P: IntPosition>(h: Span<P>, wire: &str) {
        assert_eq!(to_string(&h).unwrap(), wire);
        assert_eq!(to_string(&h.into_core()).unwrap(), wire);
        let typed = from_str::<Span<P>>(wire).unwrap();
        let core = from_str::<CoreSpanOf<P>>(wire).unwrap();
        assert_eq!(typed.raw_range(), h.raw_range());
        assert_eq!(core.raw_range(), h.raw_range());
    }

    let span = Span::try_new(Offset(!-3)..Offset(!2)).unwrap();
    let wire = r#"{"start":-3,"end":2}"#;
    roundtrip(span, wire);
    roundtrip(Span::<Point<i8>>::from_core(span.into_core()), wire);

    assert_eq!(
        from_str::<Span<Offset>>("[-3,2]").unwrap().raw_range(),
        -3..2
    );

    let cursor = from_str::<Span<Offset>>(r#"{"end":7,"start":7}"#).unwrap();
    assert!(cursor.is_empty());
    roundtrip(cursor, r#"{"start":7,"end":7}"#);

    for bad in [
        r#"{"start":3,"end":2}"#,
        r#"{"start":0,"end":128}"#,
        r#"{"start":1,"start":2,"end":3}"#,
        "[1]",
        "[1,2,3]",
    ] {
        assert!(from_str::<Span<Offset>>(bad).is_err());
        assert!(from_str::<CoreSpanOf<Offset>>(bad).is_err());
    }
}

#[cfg(feature = "serde")]
#[test]
fn only_the_endpoint_adapter_uses_the_position_codec() {
    use serde_json::{from_str, to_string};

    #[sety::position(frame = File, delta = sety::Quantity<Byte, i8>)]
    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(into = "String", try_from = "String")]
    struct Decimal(i8);

    impl From<Decimal> for String {
        fn from(p: Decimal) -> Self {
            p.raw().to_string()
        }
    }

    impl TryFrom<String> for Decimal {
        type Error = core::num::ParseIntError;

        fn try_from(s: String) -> Result<Self, Self::Error> {
            s.parse().map(Self::new)
        }
    }

    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(transparent)]
    struct Explicit(#[serde(with = "sety::serde::Endpoints::<Decimal>")] Span<Decimal>);

    let plain = r#"{"start":2,"end":5}"#;
    let encoded = r#"{"start":"2","end":"5"}"#;
    let a = from_str::<Span<Offset>>(plain).unwrap();
    let b = Span::<Decimal>::from_core(a.into_core());
    assert_eq!(to_string(&b).unwrap(), plain);
    assert_eq!(from_str::<Span<Decimal>>(plain).unwrap().raw_range(), 2..5);
    assert_eq!(to_string(&Explicit(b)).unwrap(), encoded);
    assert_eq!(from_str::<Explicit>(encoded).unwrap().0.raw_range(), 2..5);
    assert!(from_str::<Span<Decimal>>(encoded).is_err());
    assert!(from_str::<Explicit>(plain).is_err());
}
