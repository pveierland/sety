use sety::unit::{Byte, Second};

#[sety::quantity(unit=Byte, repr=[u8,u32])]
pub struct Count<T>(T);

#[sety::quantity(unit=Second)]
pub struct Time(u8);

type Integer = i64;
type Float = f64;

#[sety::quantity(unit=Byte)]
pub struct Mass(Float);

#[sety::quantity(unit=Byte)]
pub struct Size(Integer);

#[sety::position(frame=Self,delta=Size)]
pub struct Offset(Integer);

#[sety::span]
pub struct Area(sety::Span<Offset>);

// reject: duplicate representation
#[sety::quantity(unit=Byte,repr=[u32,u32])]
struct Bad<T>(T);

// reject: nonempty
#[sety::quantity(unit=Byte,repr=[])]
struct Bad<T>(T);

// reject: numeric profile
#[sety::quantity(unit=Byte,repr=[u32,i8])]
struct Bad<T>(T);

// reject: varying partner
#[sety::quantity(unit=Byte,repr=inherit)]
struct Bad<T>(T);

// reject: field supplies
#[sety::quantity(unit=Byte,repr=int)]
struct Bad(u32);

// reject: default
#[sety::quantity(unit=Byte,repr=int)]
struct Bad<T = f32>(T);

// reject: missing repr
#[sety::quantity(unit=Byte)]
struct Bad<T>(T);

// reject: Scalar
#[sety::quantity(unit=Byte)]
struct Bad(bool);

// reject: E0308
#[sety::rate(amount=Mass,per=Time)]
struct Bad(Float);

// reject: E0277
#[sety::rate(amount=Size,per=Mass)]
struct Bad(Integer);

// reject: E0271
#[sety::position(frame=Self,delta=Time)]
struct Bad(Integer);

// reject: E0599
#[sety::rate(amount=Size,per=Time,ops=all)]
struct Bad(Integer);

// reject: WidensTo
fn bad(x: Count<u32>) -> Count<u8> {
    x.cast()
}

// reject: E0277
fn bad(x: Count<u8>) -> Count<u64> {
    x.into()
}

// reject: WidensTo
fn bad(x: Area) {
    let _ = x.to_usize_range();
}

// reject: UnsignedInt
fn bad(x: Size) {
    let _ = x.split::<Byte>();
}

// reject: SignedInt
fn bad(x: Mass) {
    let _ = x.checked_abs();
}

// reject: Float
fn bad(x: Size) {
    let _ = x.is_nan();
}
