#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{
    Error,
    value::{Affine, IntPosition, IntQuantity, IntRate},
};

mod paths {
    pub use sety as units;
}

type CoreCount<T> = sety::Quantity<Byte, T>;

#[sety::unit(symbol = "B")]
pub struct Byte;

#[sety::frame(of = Byte)]
pub struct File;

#[sety::quantity(unit = Byte, ops = add, repr = unsigned_int)]
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct ByteCount<T = usize>(T);

#[sety::position(delta = ByteCount<S>, frame = File, repr = unsigned_int)]
pub struct ByteOffset<S = usize>(S);

#[sety::span(repr = unsigned_int)]
pub struct ByteRange<V = usize>(paths::units::Span<ByteOffset<V>>);

#[sety::position(frame = Self, delta = ByteCount<u64>)]
pub struct GuestVa(u64);

#[sety::quantity(unit = Self)]
pub struct Slots(u32);

#[sety::rate(amount = ByteCount<D>, per = Slots, repr = unsigned_int)]
pub struct Stride<D>(D);

#[sety::quantity(unit = Byte, repr = int)]
pub struct Change<T = i64>(T);

#[sety::position(frame = File, delta = Change<T>, repr = int)]
pub struct Coord<T>(T);

#[sety::span(repr = int)]
pub struct Segment<T>(sety::Span<Coord<T>>);

#[sety::quantity(unit = Byte, signed_delta = Delta<T::Signed>, repr = unsigned_int)]
pub struct Extent<T>(T);

#[sety::quantity(unit = Byte, extent = Extent<T::Unsigned>, repr = signed_int)]
pub struct Delta<T>(T);

#[sety::quantity(unit = Byte, repr = float)]
pub struct Sample<T = f32>(T);

#[sety::position(frame = File, delta = Sample<T>, repr = float)]
pub struct Position<T>(T);

#[sety::rate(amount = Sample<T>, per = Sample<T>, ops = all, repr = float)]
pub struct Gain<T>(T);

#[test]
fn float_widening() {
    let q: Sample<f64> = Sample::<f32>::new(-0.0).into();
    assert!(q.raw().is_sign_negative());
    let _: Position<f64> = Position::<f32>::new(1.5).into();
    let _: Gain<f64> = Gain::<f32>::new(1.5).into();
}

impl<T: sety::UnsignedInt> ByteCount<T> {
    pub const fn primitive(self) -> T {
        self.raw()
    }
}

impl ByteCount<usize> {
    pub const fn of<V>() -> Self {
        Self::new(::core::mem::size_of::<V>())
    }
}

pub fn widen<S: sety::UnsignedInt, D: sety::UnsignedInt>(n: ByteCount<S>) -> ByteCount<D>
where
    ByteCount<D>: From<ByteCount<S>>,
{
    n.into()
}

#[test]
fn defaults_and_widths() -> Result<(), Error> {
    const N: ByteCount = ByteCount::new(42);
    const RAW: usize = N.primitive();
    const ZERO: ByteCount = <ByteCount as sety::value::Quantity>::ZERO;
    const ONE: ByteCount<u8> = <ByteCount<u8> as sety::value::Quantity>::ONE;
    assert_eq!((ZERO.raw(), ONE.raw()), (0, 1));
    assert_eq!(RAW, 42);
    assert_eq!(ByteCount::of::<u64>().raw(), 8);
    let n: ByteCount<u8> = ByteCount::new(42);
    let a: ByteCount<u32> = n.into();
    let b: ByteCount = a.try_into()?;
    let c: ByteCount<u64> = b.try_into()?;
    let _: ByteCount<u64> = widen(a);
    let back: ByteCount<u8> = c.try_into()?;
    assert_eq!(back.raw(), 42);

    // Exercise Rust’s blanket TryFrom and its exact associated error.
    #[expect(
        clippy::unnecessary_fallible_conversions,
        reason = "Test the blanket TryFrom error type"
    )]
    let _: Result<ByteCount<u64>, ::core::convert::Infallible> = n.try_into();

    assert!(matches!(
        ByteCount::<u8>::try_from(ByteCount::new(256u64)),
        Err(Error::Overflow)
    ));

    let _: Stride<u64> = Stride::<u8>::new(3).into();
    let _: Delta<i64> = Delta::<i8>::new(-12).into();
    let _: Change<i16> = Change::<u8>::new(255).into();

    assert!(matches!(
        Change::<u64>::try_from(Change::new(-1i8)),
        Err(Error::Overflow)
    ));

    assert!(matches!(
        Change::<i32>::try_from(Change::new(u32::MAX)),
        Err(Error::Overflow)
    ));

    let native: Result<ByteCount, Error> = ByteCount::try_from(ByteCount::new(u64::MAX));
    assert_eq!(native.is_ok(), usize::BITS >= 64);
    assert_eq!(serde_json::to_string(&a).unwrap(), "42");
    assert!(serde_json::from_str::<ByteCount<u8>>("256").is_err());
    Ok(())
}

#[test]
fn ranges_and_links() -> Result<(), Error> {
    fn point<
        P: IntPosition<Delta: IntQuantity<Extent = Change<u32>, SignedDelta = Change<i32>>>,
    >() {
    }

    fn linked<A: IntQuantity<Extent = Extent<u16>, SignedDelta = Delta<i16>>>() {}

    fn stride<R: IntRate<Scalar = u64, Amount = ByteCount<u64>, Basis = Slots>>() {
        let n: u64 = sety::value::ScalarValue::raw(R::MAX);
        assert_eq!(n, u64::MAX);
    }

    fn guest<P: Affine<Scalar = u64, Delta = ByteCount<u64>>>() {}
    point::<Coord<i32>>();
    linked::<Delta<i16>>();
    stride::<Stride<u64>>();
    guest::<GuestVa>();
    fn consume<M: IntQuantity>() {}

    fn generic<M: IntQuantity, P: IntPosition>() {
        consume::<M::Extent>();
        consume::<sety::value::SignedDeltaOf<P>>();
    }

    generic::<Change<i8>, Coord<u32>>();
    let _: sety::Rate<Byte, Byte, u64> = sety::Rate::<Byte, Byte, u8>::new(8).into();
    let _: sety::Position<File, Byte, u64> = sety::Position::<File, Byte, u8>::new(8).into();
    let _: sety::Quantity<Byte, f64> = sety::Quantity::<Byte, f32>::new(0.5).into();
    let a = ByteRange::<u8>::try_new(ByteOffset::new(10)..ByteOffset::new(255))?;
    let b: ByteRange<u64> = a.into();
    let _: sety::CoreSpan<File, Byte, u64> = a.into_core().into();
    let end: ByteOffset<u64> = b.end();
    assert_eq!(end.raw(), 255);
    let x = ByteRange::<u32>::try_new(ByteOffset::new(0)..ByteOffset::new(256))?;
    assert!(matches!(ByteRange::<u8>::try_from(x), Err(Error::Overflow)));
    let y = Segment::<i32>::try_new(Coord::new(-1)..Coord::new(0))?;
    assert!(matches!(Segment::<u32>::try_from(y), Err(Error::Overflow)));
    Ok(())
}

fn matrix() {
    macro_rules! check {
        ($kind:ident, $a:ident, $b:ident, $err:ty) => {{
            // Independently demand the primitive error type on both host and
            // target.
            for n in [$a::MIN, 0, $a::MAX] {
                let x = $kind::<$a>::new(n);
                let y: Result<$kind<$b>, $err> = x.try_into();
                assert_eq!(y.ok().map($kind::<$b>::raw), $b::try_from(n).ok());
            }
        }};
    }

    fn require<S: sety::WidensTo<D>, D: sety::Int>() {}

    macro_rules! pairs {
        ($kind:ident, $a:ident, [$($b:ident),*], [$($c:ident),*]) => {
            $(
                require::<$a,$b>();
                let _: $b = <$b>::from(0 as $a);
                let _: $kind<$b> = $kind::<$a>::new(0).into();
                check!($kind,$a,$b,::core::convert::Infallible);
            )*
            $(
                let _: Result<$c, ::core::num::TryFromIntError> = <$c>::try_from(0 as $a);
                check!($kind,$a,$c,Error);
            )*
        }
    }

    pairs!(ByteCount, u8, [u8, u16, u32, u64, u128, usize], []);
    pairs!(ByteCount, u16, [u16, u32, u64, u128, usize], [u8]);
    pairs!(ByteCount, u32, [u32, u64, u128], [u8, u16, usize]);
    pairs!(ByteCount, u64, [u64, u128], [u8, u16, u32, usize]);
    pairs!(ByteCount, u128, [u128], [u8, u16, u32, u64, usize]);
    pairs!(ByteCount, usize, [usize], [u8, u16, u32, u64, u128]);
    pairs!(Delta, i8, [i8, i16, i32, i64, i128, isize], []);
    pairs!(Delta, i16, [i16, i32, i64, i128, isize], [i8]);
    pairs!(Delta, i32, [i32, i64, i128], [i8, i16, isize]);
    pairs!(Delta, i64, [i64, i128], [i8, i16, i32, isize]);
    pairs!(Delta, i128, [i128], [i8, i16, i32, i64, isize]);
    pairs!(Delta, isize, [isize], [i8, i16, i32, i64, i128]);

    pairs!(
        Change,
        u8,
        [u8, u16, u32, u64, u128, usize, i16, i32, i64, i128, isize],
        [i8]
    );

    pairs!(
        Change,
        u16,
        [u16, u32, u64, u128, usize, i32, i64, i128],
        [u8, i8, i16, isize]
    );

    pairs!(
        Change,
        u32,
        [u32, u64, u128, i64, i128],
        [u8, u16, usize, i8, i16, i32, isize]
    );

    pairs!(
        Change,
        u64,
        [u64, u128, i128],
        [u8, u16, u32, usize, i8, i16, i32, i64, isize]
    );

    pairs!(
        Change,
        u128,
        [u128],
        [u8, u16, u32, u64, usize, i8, i16, i32, i64, i128, isize]
    );

    pairs!(
        Change,
        usize,
        [usize],
        [u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, isize]
    );

    pairs!(
        Change,
        i8,
        [i8, i16, i32, i64, i128, isize],
        [u8, u16, u32, u64, u128, usize]
    );

    pairs!(
        Change,
        i16,
        [i16, i32, i64, i128, isize],
        [u8, u16, u32, u64, u128, usize, i8]
    );

    pairs!(
        Change,
        i32,
        [i32, i64, i128],
        [u8, u16, u32, u64, u128, usize, i8, i16, isize]
    );

    pairs!(
        Change,
        i64,
        [i64, i128],
        [u8, u16, u32, u64, u128, usize, i8, i16, i32, isize]
    );

    pairs!(
        Change,
        i128,
        [i128],
        [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, isize]
    );

    pairs!(
        Change,
        isize,
        [isize],
        [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128]
    );

    pairs!(
        CoreCount,
        u8,
        [u8, u16, u32, u64, u128, usize, i16, i32, i64, i128, isize],
        [i8]
    );

    pairs!(
        CoreCount,
        u16,
        [u16, u32, u64, u128, usize, i32, i64, i128],
        [u8, i8, i16, isize]
    );

    pairs!(
        CoreCount,
        u32,
        [u32, u64, u128, i64, i128],
        [u8, u16, usize, i8, i16, i32, isize]
    );

    pairs!(
        CoreCount,
        u64,
        [u64, u128, i128],
        [u8, u16, u32, usize, i8, i16, i32, i64, isize]
    );

    pairs!(
        CoreCount,
        u128,
        [u128],
        [u8, u16, u32, u64, usize, i8, i16, i32, i64, i128, isize]
    );

    pairs!(
        CoreCount,
        usize,
        [usize],
        [u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, isize]
    );

    pairs!(
        CoreCount,
        i8,
        [i8, i16, i32, i64, i128, isize],
        [u8, u16, u32, u64, u128, usize]
    );

    pairs!(
        CoreCount,
        i16,
        [i16, i32, i64, i128, isize],
        [u8, u16, u32, u64, u128, usize, i8]
    );

    pairs!(
        CoreCount,
        i32,
        [i32, i64, i128],
        [u8, u16, u32, u64, u128, usize, i8, i16, isize]
    );

    pairs!(
        CoreCount,
        i64,
        [i64, i128],
        [u8, u16, u32, u64, u128, usize, i8, i16, i32, isize]
    );

    pairs!(
        CoreCount,
        i128,
        [i128],
        [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, isize]
    );

    pairs!(
        CoreCount,
        isize,
        [isize],
        [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128]
    );
}

#[test]
fn width_pairs() {
    matrix();
}

#[test]
fn automatic_scalar_access() {
    use sety::value::ScalarValue;

    fn round_trip<V: ScalarValue>(v: V) -> V {
        let x: V::Scalar = v.into_core().raw();
        V::new(x)
    }

    assert_eq!(round_trip(ByteCount::<u8>::new(42)).raw(), 42);
    assert_eq!(round_trip(ByteOffset::<u32>::new(6)).raw(), 6);
    assert_eq!(round_trip(Stride::<u16>::new(7)).raw(), 7);
    let bits = 0xfff8_0000_0000_0023;

    assert_eq!(
        round_trip(Gain::<f64>::new(f64::from_bits(bits)))
            .raw()
            .to_bits(),
        bits
    );
}
