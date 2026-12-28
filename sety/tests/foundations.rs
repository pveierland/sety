#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use core::{
    cmp::Ordering,
    fmt::Debug,
    hash::Hash,
    marker::PhantomPinned,
    mem::{align_of, size_of},
    panic::{RefUnwindSafe, UnwindSafe},
};

use sety::{
    Element, Error, Frame, Int, Position, Quantity, Rate, Ratio, Scalar, Span, Symbol, Unit,
    UnsignedInt, WidensTo,
    unit::{Byte, Kibi, Second},
    value::{self, ScalarValue, Value},
};

// This marker intentionally lacks all data traits and cannot cross threads.
#[expect(dead_code, reason = "The field types control the marker’s auto traits")]
struct Private(core::cell::UnsafeCell<PhantomPinned>, std::rc::Rc<()>);

type PrivateUnit = Element<Private>;

impl Frame for Private {
    type Base = PrivateUnit;
}

fn marker<
    M: Send + Sync + Unpin + UnwindSafe + RefUnwindSafe + Copy + Default + Debug + Ord + Hash,
>() {
    assert_eq!(M::default(), M::default());
}

fn safe<T: Send + Sync + Unpin + UnwindSafe + RefUnwindSafe>() {}

fn generic_storage<T: Scalar>() {
    safe::<Quantity<PrivateUnit, T>>();
    safe::<Position<Private, PrivateUnit, T>>();
    safe::<Rate<PrivateUnit, PrivateUnit, T>>();
}

fn repeat<T: Scalar>(x: <T::Magnitude as Scalar>::Magnitude) -> T::Magnitude {
    x
}

fn host<T: UnsignedInt + WidensTo<usize>>()
where
    usize: WidensTo<T>,
{
}

#[derive(Clone, Copy)]
struct Manual(u16);

impl Value for Manual {
    type Core = Quantity<Byte, u16>;

    fn into_core(self) -> Self::Core {
        Quantity::new(self.0)
    }

    fn from_core(x: Self::Core) -> Self {
        Self(x.raw())
    }
}

fn codec<V: ScalarValue<Scalar: Int>>(v: V) -> V {
    V::new(v.raw())
}

fn via_core<V: ScalarValue>(value: V) -> V {
    let raw: V::Scalar = value.into_core().raw();
    V::from_core(V::Core::new(raw))
}

fn accepts_host_index<I: value::IntPosition>()
where
    usize: WidensTo<I::Scalar>,
{
}

fn own_extent<M: value::IntQuantity<Scalar: UnsignedInt, Extent = M>>(m: M) -> M::Extent {
    m
}

const fn rate_limits<R: value::IntRate>() -> (R, R) {
    const fn integer<Q: value::IntQuantity>() {}
    integer::<R::Amount>();
    integer::<R::Basis>();
    (R::MIN, R::MAX)
}

#[test]
fn scalar_representation() {
    assert_eq!(via_core(Manual(9)).0, 9);
    assert_eq!(<Manual as ScalarValue>::new(71).raw(), 71);
    accepts_host_index::<Position<Private, PrivateUnit, usize>>();
    let n = Quantity::<Byte, u16>::new(7);
    assert_eq!(own_extent(n).raw(), 7);
    type Speed = Rate<Byte, Second, i32>;
    const LIMITS: (Speed, Speed) = rate_limits::<Speed>();
    assert_eq!(LIMITS.0.raw(), i32::MIN);
    assert_eq!(LIMITS.1.raw(), i32::MAX);

    for bits in [0, 0x8000_0000, 0x7fc0_0001, 0xffc0_0023] {
        let x = Position::<Private, PrivateUnit, f32>::new(f32::from_bits(bits));
        assert_eq!(via_core(x).raw().to_bits(), bits);
    }
}

#[test]
fn normalized_partners() {
    assert_eq!(codec(Manual(9)).0, 9);
    assert_eq!(repeat::<i16>(44), 44);

    host::<usize>();
    let bits = 0xffc00001;

    assert_eq!(
        <Quantity<Byte, f32> as ScalarValue>::new(f32::from_bits(bits))
            .raw()
            .to_bits(),
        bits
    );
}

#[test]
fn marker_independence() {
    #[derive(Default)]
    struct Table<U: Unit> {
        marker: U,
    }

    assert_eq!(
        Table::<Element<Private>>::default().marker,
        Element::default()
    );

    assert_eq!(
        Table::<Kibi<PrivateUnit>>::default().marker,
        Kibi::<PrivateUnit>::default()
    );

    marker::<Byte>();
    marker::<Second>();
    marker::<Element<Private>>();
    marker::<Kibi<PrivateUnit>>();
    generic_storage::<u64>();
    safe::<sety::CoreSpan<Private, PrivateUnit, u8>>();
    safe::<Span<Position<Private, PrivateUnit, u8>>>();
    assert_eq!(size_of::<Quantity<PrivateUnit, u64>>(), 8);
    assert_eq!(size_of::<sety::CoreSpan<Private, PrivateUnit, u64>>(), 16);

    assert_eq!(
        align_of::<Rate<PrivateUnit, PrivateUnit, u64>>(),
        align_of::<u64>()
    );

    assert_eq!(size_of::<Element<Private>>(), 0);
    assert_eq!(size_of::<Kibi<PrivateUnit>>(), 0);
}

#[cfg(feature = "zerocopy-0_8")]
#[test]
fn byte_layout() {
    use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned};
    fn layout<T: Immutable + IntoBytes + KnownLayout + Unaligned>() {}
    fn read<T: FromBytes>() {}
    layout::<Quantity<PrivateUnit, u8>>();
    layout::<Position<Private, PrivateUnit, u8>>();
    layout::<sety::CoreSpan<Private, PrivateUnit, u8>>();
    layout::<Span<Position<Private, PrivateUnit, u8>>>();
    layout::<Rate<PrivateUnit, PrivateUnit, u8>>();
    read::<Quantity<PrivateUnit, u8>>();
    read::<Position<Private, PrivateUnit, u8>>();
    read::<Rate<PrivateUnit, PrivateUnit, u8>>();
}

#[test]
#[deny(unused_must_use)]
fn metadata() {
    const MAX: u128 = u128::MAX;
    const LO: Ratio = sety::unwrap(sety::numerator(MAX).over(MAX - 1).try_ratio());
    const HI: Ratio = sety::unwrap(sety::numerator(MAX - 1).over(MAX - 2).try_ratio());
    const CMP: Ordering = LO.const_cmp(HI);
    assert_eq!(CMP, Ordering::Less);
    assert!(LO < HI);
    assert_eq!(LO.checked_mul(LO.recip()), Some(Ratio::ONE));

    assert_eq!(
        sety::numerator(1).over(0).try_ratio(),
        Err(Error::InvalidRatio)
    );

    assert_eq!(
        sety::numerator(0).over(1).try_ratio(),
        Err(Error::InvalidRatio)
    );

    assert_eq!(
        sety::numerator(2).over(4).try_ratio().unwrap().to_string(),
        "1/2"
    );

    assert_eq!(Ratio::ONE.to_string(), "1");
    assert_eq!(Symbol::try_new(""), Err(Error::EmptySymbol));
    assert_eq!(Kibi::<Byte>::SYMBOL.unwrap().to_string(), "KiB");
    const _: () = sety::unwrap(Ok(()));
}

mod declared {
    use super::*;

    #[sety::quantity(unit = Byte)]
    struct Length(u32);

    #[sety::position(frame = Self, delta = Length)]
    struct Cursor(u32);

    #[sety::quantity(unit = Byte)]
    struct Offset(i32);

    #[sety::position(frame = Self, delta = Offset)]
    struct Coordinate(i32);

    #[sety::quantity(unit = Second)]
    struct Seconds(u16);

    #[sety::rate(amount = Length, per = Seconds)]
    struct Speed(u32);

    #[sety::unit(of = Kibi<Byte>,factor(4))]
    struct Page;

    #[sety::unit(of = Page, factor(512))]
    struct HugePage;

    fn extent<P: value::IntPosition>(
        x: <value::ExtentOf<P> as value::IntQuantity>::Extent,
    ) -> value::ExtentOf<P> {
        x
    }

    fn signed<Q: value::IntQuantity>(
        x: <Q::SignedDelta as value::IntQuantity>::SignedDelta,
    ) -> Q::SignedDelta {
        x
    }

    fn shift<P: value::UnsignedPosition>(x: value::ExtentOf<P>) -> P::Delta {
        x
    }

    fn speed<R: value::IntRate<Scalar = u32, Basis = Seconds, Amount = Length>>(x: R) -> u32 {
        x.raw()
    }

    const fn extrema<P: value::IntPosition>() -> (P, P) {
        (P::MIN, P::MAX)
    }

    fn affine<V: value::Affine>(x: V::Delta) -> V::Scalar {
        x.raw()
    }

    fn advance<V>(v: V, d: V::Delta) -> Option<V>
    where
        V: value::Affine + sety::ops::CheckedAdd<<V as value::Affine>::Delta, Output = V>,
    {
        v.checked_add(d)
    }

    #[test]
    fn linked_components() {
        const C: (Cursor, Cursor) = extrema::<Cursor>();
        assert_eq!(C.0.raw(), 0);
        assert_eq!(C.1.raw(), u32::MAX);

        let parts = sety::numerator(Length::new(1))
            .over(Length::new(3))
            .into_core();

        assert_eq!(parts.numerator().raw(), 1);
        assert_eq!(parts.denominator().raw(), 3);
        assert_eq!(shift::<Cursor>(Length::new(1)).raw(), 1);
        assert_eq!(affine::<Cursor>(Length::new(3)), 3);
        assert_eq!(advance(Cursor::new(5), Length::new(3)).unwrap().raw(), 8);
        assert!(advance(C.1, Length::new(1)).is_none());
        let x: Quantity<Byte, u32> = extent::<Coordinate>(Quantity::new(255));
        assert_eq!(x.raw(), 255);
        let y: Quantity<Byte, i32> = signed::<Length>(Quantity::new(-4));
        assert_eq!(y.raw(), -4);
        assert_eq!(via_core(Cursor::new(2)).raw(), 2);
        assert_eq!(own_extent(Length::new(5)).raw(), 5);
        const LIMITS: (Speed, Speed) = rate_limits::<Speed>();
        assert_eq!(LIMITS.0.raw(), 0);
        assert_eq!(LIMITS.1.raw(), u32::MAX);
        assert_eq!(speed(via_core(Speed::new(3))), 3);
        assert_eq!(codec(Speed::new(4)).raw(), 4);
        assert_eq!(Kibi::<Page>::SYMBOL, None);
        assert_eq!(HugePage::RATIO.unwrap().numerator(), 16_777_216);
        fn base<U: Unit<Base = sety::unit::Bit>>() {}
        base::<HugePage>();
    }
}

#[test]
fn metadata_display() {
    use core::fmt::{self, Write};

    #[sety::unit(symbol = "µ🦀")]
    struct Glyph;

    let symbol = Kibi::<Byte>::SYMBOL.unwrap();
    let literal = Symbol::try_new("KiB").unwrap();
    assert_eq!(symbol.to_string(), literal.to_string());
    assert_ne!(symbol, literal);
    assert_eq!(symbol.prefix(), Some("Ki"));
    assert_eq!(symbol.text(), Some("B"));
    assert_eq!(format!("{symbol:>6}"), "   KiB");
    assert_eq!(format!("{symbol:5}"), "KiB  ");
    let glyph = Kibi::<Glyph>::SYMBOL.unwrap();
    assert_eq!(format!("{glyph:·^7}"), "·Kiµ🦀··");
    assert_eq!(format!("{glyph:>5.3}"), "  Kiµ");
    assert_eq!(format!("{glyph:.1}"), "K");
    assert_eq!(format!("{glyph:.0}"), "");
    assert_eq!(format!("{glyph:.20}"), "Kiµ🦀");

    let long =
        Symbol::try_new("long unit symbol repeated past a fixed-size numeric buffer").unwrap();

    assert_eq!(format!("{long:>3}"), long.text().unwrap());

    let ratio = sety::numerator(6).over(4).try_ratio().unwrap();
    assert_eq!(format!("{ratio:8}"), "     3/2");
    assert_eq!(format!("{ratio:·^8.1}"), "··3/2···");
    assert_eq!(format!("{ratio:<6.0}"), "3/2   ");
    assert_eq!(format!("{:>3}", Ratio::ONE), "  1");

    let wide = sety::numerator(u64::MAX as u128)
        .over(u64::MAX as u128 - 1)
        .try_ratio()
        .unwrap();

    assert_eq!(
        format!("{wide:*>42}"),
        "*18446744073709551615/18446744073709551614"
    );

    struct Refuse;

    impl Write for Refuse {
        fn write_str(&mut self, _: &str) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    assert!(write!(Refuse, "{symbol}").is_err());
    assert!(write!(Refuse, "{ratio}").is_err());
    assert!(write!(Refuse, "{symbol:>10}").is_err());
    assert!(write!(Refuse, "{ratio:>10}").is_err());
}

#[test]
fn catalog_and_terms() {
    use sety::{
        Difference, numerator, prefix,
        unit::{Bit, Exbi, Hour, Micro, Minute, Prefixed},
    };

    const THREE_HALVES: Ratio = sety::unwrap(numerator(6).over(4).try_ratio());
    assert_eq!(THREE_HALVES.terms(), numerator(3).over(2));
    assert_eq!(numerator(-2i8).over(0).denominator(), 0);
    assert_eq!(Bit::RATIO, Some(Ratio::ONE));
    assert_eq!(Byte::RATIO.unwrap().numerator(), 8);
    assert_eq!(Exbi::<Byte>::RATIO.unwrap().numerator(), 1 << 63);
    assert_eq!(Kibi::<Byte>::RATIO.unwrap().numerator(), 8192);
    assert_eq!(Minute::RATIO.unwrap().numerator(), 60);
    assert_eq!(Hour::RATIO.unwrap().numerator(), 3600);
    assert_eq!(Micro::<Second>::RATIO.unwrap().denominator(), 1_000_000);
    assert_eq!(Micro::<Second>::SYMBOL.unwrap().to_string(), "µs");
    let _: Prefixed<prefix::Kibi, Byte> = Kibi::<Byte>::default();
    marker::<prefix::Kibi>();
    marker::<Prefixed<prefix::Kibi, PrivateUnit>>();
    assert_eq!(Difference::<u8>::Empty.into_iter().next(), None);
    assert_eq!(Difference::One(3).into_iter().collect::<Vec<_>>(), [3]);

    assert_eq!(
        Difference::Two(2, 9).into_iter().rev().collect::<Vec<_>>(),
        [9, 2]
    );
}

#[test]
fn nominal_scales_and_models() {
    use sety::{Prefix, index::SliceExt, unit::Prefixed};

    #[sety::prefix(factor(12), symbol = "dz")]
    struct Dozen;

    #[sety::prefix(factor(2, 4), symbol = "h")]
    struct Half;

    #[sety::quantity(unit = Self, symbol = "px")]
    struct Pixels(u16);

    #[sety::unit(element = Private)]
    struct PrivateRow;

    #[sety::unit(element = T)]
    struct Slot<T: 'static>(core::marker::PhantomData<fn(T) -> T>);

    #[sety::frame(of = Slot<T>)]
    struct Arena<T: 'static>(core::marker::PhantomData<fn(T) -> T>);

    #[sety::unit(of = Prefixed<Dozen,Byte>)]
    struct Record;

    #[sety::frame(of = Kibi<Byte>)]
    struct File;

    fn file<F: sety::Frame<Base = sety::unit::Bit>>() {}
    file::<File>();
    assert_eq!(Record::RATIO.unwrap().numerator(), 96);
    assert_eq!(Prefixed::<Dozen, Byte>::SYMBOL, None);
    assert_eq!(Prefixed::<Half, PrivateRow>::SYMBOL, None);
    type Px = <Pixels as value::Affine>::Unit;
    assert_eq!(Prefixed::<Half, Px>::SYMBOL, None);
    let label = sety::unit_label!(Prefixed<Half, Px>);
    assert_eq!(label.symbol().unwrap().to_string(), "hpx");
    assert_eq!(<Half as Prefix>::Factor::RATIO.unwrap().denominator(), 2);
    marker::<Prefixed<Half, PrivateUnit>>();
    let raw: &[Private] = &[];
    type Key = Position<Arena<Private>, Slot<Private>, usize>;
    assert!(raw.indexed::<Key>().is_empty());
}
