//! Absolute scales wider than u64 remain valid. Composite scale keys fail
//! on projection, including conversions to the same forged unit.
#![allow(dead_code)]

use sety::{
    CoreSpan, Position, Rate,
    unit::{Day, Exa, Second},
};

#[sety::frame(of = Exa<Day>)]
pub struct Clock<T: 'static>(core::marker::PhantomData<fn(T) -> T>);

type Point<T> = Position<Clock<()>, Second, T>;
type Interval<T> = CoreSpan<Clock<()>, Second, T>;
type Amount<T> = Rate<Exa<Day>, Second, T>;
type Per<T> = Rate<Second, Exa<Day>, T>;

#[cfg(point)]
const _: () = sety::convert::assert_total::<Point<u8>, Point<u16>>();

#[cfg(rounded)]
const _: () = sety::convert::assert_total_round::<Point<u8>, Point<u16>>();

#[cfg(interval)]
const _: () = sety::convert::assert_total::<Interval<u8>, Interval<u16>>();

#[cfg(amount)]
const _: () = sety::convert::assert_total::<Amount<u8>, Amount<u16>>();

#[cfg(per)]
const _: () = sety::convert::assert_total::<Per<u8>, Per<u16>>();

#[cfg(view)]
pub fn empty_view() -> bool {
    sety::index::Indexed::<Point<usize>, ()>::associate(&[]).is_empty()
}

#[cfg(table)]
pub fn empty_table() -> bool {
    type Key = Position<ValidClock, Exa<Day>, u8>;

    sety::index::IndexTable::<Key, ()>::try_from_vec(Vec::new())
        .unwrap()
        .is_empty()
}

struct ValidClock;

impl sety::Frame for ValidClock {
    type Base = Second;
}

type LargeAmount = sety::Quantity<Exa<Day>, u8>;

#[cfg(atomic_new)]
pub fn new_cell(value: LargeAmount) -> sety::atomic::Atomic<LargeAmount> {
    sety::atomic::Atomic::new(value)
}

#[cfg(atomic_macro)]
pub fn initialized_cell(value: LargeAmount) -> sety::atomic::Atomic<LargeAmount> {
    sety::atomic!(value)
}

#[cfg(atomic_frame)]
pub fn position_cell(value: Point<u8>) -> sety::atomic::Atomic<Point<u8>> {
    sety::atomic::Atomic::new(value)
}

#[cfg(any(composite, reciprocal, identity))]
mod invalid {
    use sety::{
        __support::{End, Form, NInt, PInt, Term, U},
        Quantity, Unit,
    };

    type Forged = Form<End, Term<U<4>, PInt<U<1>>>>;
    type Reciprocal = Form<End, Term<U<9>, NInt<U<1>>>>;

    #[cfg(composite)]
    const _: Option<sety::Ratio> = Forged::RATIO;

    #[cfg(reciprocal)]
    const _: Option<sety::Ratio> = Reciprocal::RATIO;

    #[cfg(identity)]
    const _: Result<Quantity<Forged, u8>, sety::Error> = Quantity::<Forged, u8>::ZERO.try_to();
}
