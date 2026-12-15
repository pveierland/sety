#![no_std]
#![allow(dead_code)]
use sety::{__support::Selector, ReprFor};

// For an excluded primitive only the first impl can be selected.
// An unwanted impl makes the underscore in the probe ambiguous.
trait Excluded<F, K> {
    fn check() {}
}

impl<F, T> Excluded<F, ()> for T {}
impl<F: Selector, T: ReprFor<F>> Excluded<F, u8> for T {}
fn admitted<F: Selector, T: ReprFor<F>>() {}
fn infallible<A, B: From<A>>() {}
fn fallible<A, B: TryFrom<A, Error = sety::Error>>() {}
fn primitive<A, B: TryFrom<A, Error = core::num::TryFromIntError>>() {}
