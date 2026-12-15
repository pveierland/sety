use sety::{
    Quantity, Rounding,
    unit::{Byte, Kibi, Milli, Nano, Second},
};

use super::Bytes;

#[unsafe(no_mangle)]
pub fn widen(value: Quantity<Kibi<Byte>, u32>) -> Bytes<u64> {
    value.to()
}

#[unsafe(no_mangle)]
pub fn split(value: Bytes<u64>) -> (Quantity<Kibi<Byte>, u64>, Bytes<u64>) {
    value.split()
}

#[unsafe(no_mangle)]
pub fn millis(value: Quantity<Nano<Second>, u64>) -> Quantity<Milli<Second>, u64> {
    value.total_round_to(Rounding::Floor)
}

#[unsafe(no_mangle)]
pub fn approx(value: Quantity<Nano<Second>, f64>) -> Quantity<Milli<Second>, f64> {
    value.approx_to()
}

#[unsafe(no_mangle)]
pub fn multiple(value: Bytes<u64>, step: Bytes<u64>) -> bool {
    value.is_multiple_of(step)
}

#[unsafe(no_mangle)]
pub fn round_down(value: Bytes<u64>, divisor: u64) -> Option<Bytes<u64>> {
    value.checked_div(divisor, Rounding::Floor)
}

#[unsafe(no_mangle)]
pub fn widen_generic(value: Quantity<Kibi<Byte>, u32>) -> Bytes<u64> {
    sety::convert::total(value)
}

#[unsafe(no_mangle)]
pub fn widen_macro(value: Quantity<Kibi<Byte>, u32>) -> super::ByteCount {
    sety::const_convert!(value => super::ByteCount, total)
}

#[unsafe(no_mangle)]
pub fn midpoint(a: Bytes<i64>, b: Bytes<i64>) -> Bytes<i64> {
    a.midpoint(b, Rounding::Floor)
}

pub struct File;

impl sety::Frame for File {
    type Base = sety::unit::Bit;
}

#[unsafe(no_mangle)]
pub fn reverse_sum(span: sety::CoreSpan<File, Byte, u64>) -> u64 {
    span.iter().rfold(0u64, |sum, x| sum.wrapping_add(x.raw()))
}

#[unsafe(no_mangle)]
pub fn width(value: Bytes<u16>) -> Bytes<usize> {
    value.into()
}

#[unsafe(no_mangle)]
pub fn narrow(value: Bytes<u64>) -> Result<Bytes<u32>, sety::Error> {
    value.try_into()
}
