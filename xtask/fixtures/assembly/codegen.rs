#![no_std]

use sety::{Quantity, unit::Byte};

type Bytes<T> = Quantity<Byte, T>;

#[sety::quantity(unit = Byte, ops = none)]
pub struct ByteCount(u64);

#[unsafe(no_mangle)]
pub fn add_control(a: u64, b: u64) -> Option<u64> {
    a.checked_add(b)
}

#[unsafe(no_mangle)]
pub fn add_core(a: Bytes<u64>, b: Bytes<u64>) -> Option<Bytes<u64>> {
    a.checked_add(b)
}

#[unsafe(no_mangle)]
pub fn add_nominal(a: ByteCount, b: ByteCount) -> Option<ByteCount> {
    a.checked_add(b)
}

#[unsafe(no_mangle)]
pub fn mixed_control(a: i32, b: u32) -> Option<i32> {
    a.checked_add_unsigned(b)
}

#[unsafe(no_mangle)]
pub fn mixed_core(a: Bytes<i32>, b: Bytes<u32>) -> Option<Bytes<i32>> {
    a.checked_add_unsigned(b)
}

#[cfg(not(add_only))]
mod arithmetic;

#[cfg(all(not(add_only), not(debug_assertions)))]
mod domains;

#[cfg(not(add_only))]
mod indexing;

#[cfg(all(not(add_only), not(debug_assertions)))]
mod atomic;
