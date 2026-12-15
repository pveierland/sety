#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{
    Error, Int, ReprFor,
    unit::{Byte, Second},
    value::{ExtentOf, SignedDeltaOf},
};

mod wire {
    use super::Byte;
    sety::type_set!(pub Widths = [u64, u32]);

    #[sety::quantity(unit = Byte, repr = Widths, ops = all)]
    pub struct Count<T = u64>(T);
}

use wire::Count as Bytes;

#[sety::frame(of = Byte)]
struct V;

type Identity<T> = T;

#[sety::position(frame = V, delta = Bytes<Identity<T>>, repr = inherit, ops = all)]
struct At<T>(T);

#[sety::span(repr = inherit)]
struct Region<S>(sety::Span<At<S>>);

#[sety::quantity(unit = Second)]
struct Seconds(u16);

#[sety::rate(amount = Bytes<D>, per = Seconds, repr = inherit)]
struct Speed<D>(D);

#[sety::quantity(unit = Byte, repr = [u32, u64], signed_delta = Movement<T::Signed>)]
struct Size<T>(T);

#[sety::quantity(unit = Byte, repr = inherit, extent = Size<T::Unsigned>)]
struct Movement<T>(T);

#[sety::quantity(unit = Byte, repr = [u32, i32, i64, u64], conversion_traits = none)]
struct Both<S>(S);

#[sety::quantity(unit = Byte, repr = float)]
struct Reading<T>(T);

#[sety::quantity(unit = Self, symbol = "msg")]
struct Messages(u16);

#[sety::position(frame = Self, delta = Messages)]
struct Cursor(u16);

fn count<T: ReprFor<Bytes<T>>>(x: T) -> Bytes<T> {
    Bytes::new(x)
}

fn defaulted<T: ReprFor<Bytes>>(x: T) -> Bytes<T> {
    Bytes::new(x)
}

fn broaden<T: ReprFor<wire::Widths>>(x: T) -> Both<T> {
    Both::new(x)
}

fn checked<T: Int + ReprFor<At<T>>, S: Int + ReprFor<At<S>>>(x: At<T>) -> Result<At<S>, Error> {
    x.try_cast()
}

fn project<T: Int + ReprFor<Size<T>>>(n: Size<T>) -> Movement<T::Signed> {
    n.checked_signed_diff(n).unwrap()
}

#[test]
fn named_and_inherited_admission_preserves_the_nominal_family() {
    const A: Bytes<u64> = Bytes::<u32>::new(300).cast();
    assert_eq!(count(42u32).raw(), 42);
    assert_eq!(defaulted(11u64).raw(), 11);
    assert_eq!(broaden(42u32).raw(), 42);
    assert_eq!(A.raw(), 300);
    let at: At<u64> = checked(At::new(8u32)).unwrap();
    let _: ExtentOf<At<u32>> = Bytes::<u32>::ONE;
    let _: SignedDeltaOf<At<u32>> = sety::Quantity::<Byte, i32>::ONE;
    let interval = Region::try_new(At::new(3u64)..at).unwrap();
    assert_eq!(interval.len().raw(), 5);
    let compact: Region<u32> = interval.try_into().unwrap();
    assert_eq!(compact.span().raw_range(), 3..8);
    let widened: Region<u64> = compact.into();
    assert_eq!(widened.raw_range(), 3..8);
    assert_eq!(widened.relative_range(compact.cast::<u64>()), Some(0..5));

    assert_eq!(
        Speed::new(3u32)
            .checked_apply(Seconds::new(4))
            .unwrap()
            .raw(),
        12
    );

    assert_eq!(Reading::<f64>::from(Reading::new(1.25f32)).raw(), 1.25);
    assert_eq!(project(Size::new(4u32)).raw(), 0);
    assert_eq!(Both::<i32>::new(-1).try_cast::<u64>(), Err(Error::Overflow));
    assert_eq!(Cursor::ORIGIN.checked_add(Messages::ONE).unwrap().raw(), 1);
    assert_eq!(Messages::new(3).to_string(), "3 msg");
}
