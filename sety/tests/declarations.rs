#![cfg_attr(sety_nightly, feature(const_trait_impl))]
#![deny(unused_qualifications, dead_code)]

use sety::{Rounding, Span, Unit};

#[sety::prefix(symbol = "X", factor(0x10u64, 2))]
pub struct Eight;

#[sety::unit(symbol = "px")]
pub struct Pixel;

#[sety::unit(of = Pixel, factor(1,2))]
pub struct HalfPixel;

#[sety::frame(of = Pixel)]
pub struct Screen;

#[sety::quantity(unit = Pixel,signed_delta = Move<S::Signed>,ops = all, repr = unsigned_int)]
pub struct Count<S = u32>(S);

#[sety::quantity(unit = Pixel,extent = Count<D::Unsigned>,ops = affine, repr = signed_int)]
pub struct Move<D = i32>(D);

#[sety::position(frame = Screen,delta = Move<V>,ops = affine, repr = signed_int)]
pub struct X<V = i32>(V);

#[sety::span(repr = signed_int)]
pub struct Row<T = i32>(Span<X<T>>);

#[sety::quantity(unit = Self)]
pub struct Seconds(u16);

#[sety::rate(amount = Count<S>,per = Seconds, repr = unsigned_int)]
pub struct Speed<S = u32>(S);

#[test]
fn signed_partners() {
    const ROW: Row<i8> = sety::unwrap(Row::try_new(X::new(-5)..X::new(10)));
    let wide: Row<i64> = ROW.into();
    let len: Count<u64> = wide.len();
    assert_eq!(len.raw(), 15);
    assert_eq!(wide.end() - wide.start(), Move::new(15i64));
    assert_eq!(ROW.iter().count(), 15);
    assert_eq!(ROW.checked_chunks(Count::new(4)).unwrap().count(), 4);
    assert_eq!(format!("{ROW:?}"), "Row(-5..10)");
    let speed = Speed::new(2u64);
    let (n, r) = speed.checked_inverse_split(len).unwrap();
    assert_eq!((n.raw(), r.raw()), (7, 1));
    assert_eq!(speed.checked_apply(n), Some(Count::new(14)));
    assert_eq!(len.split::<sety::unit::Prefixed<Eight, Pixel>>().0.raw(), 1);

    assert_eq!(
        <sety::unit::Prefixed<Eight, Pixel>>::RATIO
            .unwrap()
            .numerator(),
        8
    );
}

#[sety::quantity(unit = Pixel, ops = all, repr = int)]
pub struct Change<I>(I);

#[sety::position(frame = Screen,delta = Change<T>,ops = all, repr = int)]
pub struct Location<T>(T);

#[sety::span(repr = int)]
pub struct Block<T>(Span<Location<T>>);

#[sety::rate(amount = Change<T>,per = Change<T>, repr = int)]
pub struct Ratio<T>(T);

#[test]
fn mixed_sign() {
    let a = Change::new(3i16);
    let b: Change<u8> = a.try_into().unwrap();
    assert_eq!((2 * a - a).raw(), 3);
    assert_eq!(a.checked_neg().unwrap().raw(), -3);
    assert_eq!(b.midpoint(Change::new(4), Rounding::Floor), b);
    assert_eq!([a, a].iter().sum::<Change<i16>>().raw(), 6);
    let h = Block::try_new(Location::new(4u8)..Location::new(9)).unwrap();
    assert_eq!(h.to_usize_range(), 4..9);
    let signed: Block<i16> = h.into();
    assert_eq!(signed.len().raw(), 5);
}

#[sety::quantity(unit = Pixel, ops = all, repr = float)]
pub struct Sample<T>(T);

#[sety::position(frame = Screen,delta = Sample<T>,ops = all, repr = float)]
pub struct Point<T>(T);

#[sety::rate(amount = Sample<T>,per = Sample<T>,ops = all, repr = float)]
pub struct Gain<T>(T);

#[test]
fn float_members() {
    let y = Sample::new(3f32);
    let gain = Gain::from_pair(y, Sample::new(1.5));
    assert_eq!((gain * y).raw(), 6.0);
    let x: Sample<f64> = y.into();
    assert_eq!(x.float_midpoint(Sample::new(5.0)).raw(), 4.0);
}

type Storage = u64;

#[sety::quantity(
    unit = Self,
    symbol = "B",
    traits = explicit,
    format(display = raw, numeric = core)
)]
#[derive(Clone, Copy)]
#[repr(transparent)]
#[must_use = "use the size"]
pub struct Size(Storage);

#[sety::position(frame = Self, delta = Size)]
pub struct Offset(u64);

#[sety::span]
pub struct Section(Span<Offset>);

#[test]
fn concrete_alias() {
    let section = Section::try_new(Offset::new(0)..Offset::new(15)).unwrap();
    assert_eq!(section.len().raw(), 15);
    assert_eq!(format!("{} {:x}", section.len(), section.len()), "15 f B");
}

#[sety::unit(element = T)]
pub struct Slot<T: 'static>(::core::marker::PhantomData<fn(T) -> T>);

#[sety::frame(of = Slot<T>)]
pub struct Table<T: 'static>(::core::marker::PhantomData<fn(T) -> T>);

#[sety::quantity(unit = Slot<u16>)]
pub struct Slots(u8);

#[sety::position(frame = Table<u16>,delta = Slots,index(element = u16))]
pub struct Key(u8);

#[sety::span(index(element = u16))]
pub struct Keys(Span<Key>);

#[test]
fn native_indices() {
    let mut data = [0u16; 3];
    let keys = Keys::try_new(Key::new(1)..Key::new(3)).unwrap();
    data[Key::new(1)] = 4;
    assert_eq!(&data[keys], &[4, 0]);
    let indices: fn(Keys) -> ::core::ops::Range<usize> = Keys::to_usize_range;
    assert_eq!(indices(keys), 1..3);
    const EMPTY: ::core::ops::Range<usize> = Keys::empty_at(Key::new(1)).to_usize_range();
    assert_eq!(EMPTY, 1..1);
}

mod hygiene {
    #![deny(missing_docs)]
    use sety as units;

    #[expect(
        non_camel_case_types,
        reason = "Shadow the primitive to check generated paths"
    )]
    type u32 = i16;

    /// Bits counted in an application-defined width.
    #[units::quantity(unit = units::unit::Bit, crate_path = units, repr = unsigned_int)]
    pub struct Bits<S = u32>(S);

    /// An independent counter using the same unit.
    #[units::quantity(unit = units::unit::Bit, crate_path = units)]
    pub struct Counter(u32);

    /// Location measured in bits with the primitive core displacement.
    #[units::position(frame = Self,delta = units::Quantity<units::unit::Bit,u8>, crate_path = units)]
    pub struct Cursor(u8);

    /// Bit interval.
    #[units::span(crate_path = units)]
    pub struct BitsRange(units::Span<Cursor>);

    #[test]
    fn paths_and_defaults() {
        let _: u32 = -1;
        let bits: Bits = Bits::new(70_000);
        let counter = Counter::new(bits.raw());
        assert_eq!(counter.raw(), 70_000);
        let bounds = BitsRange::try_new(Cursor::new(0)..Cursor::new(3)).unwrap();
        assert_eq!(bounds.to_usize_range(), 0..3);
    }
}

#[cfg(sety_nightly)]
#[test]
fn const_traits() {
    use sety::{
        ops::{CheckedAdd, CheckedMul, CheckedSub},
        value::{ScalarValue, Value},
    };

    const N: Count<u8> = <Count<u8> as ScalarValue>::new(3);
    const SUM: Count<u8> = CheckedAdd::checked_add(N, N).unwrap();
    const REST: Count<u8> = CheckedSub::checked_sub(SUM, N).unwrap();
    const RESULT: Count<u8> = CheckedMul::checked_mul(REST, 4).unwrap();
    const RAW: u8 = Value::into_core(RESULT).raw();
    assert_eq!(RAW, 12);
}
