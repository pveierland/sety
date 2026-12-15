//! Representation changes, borrowed data and unit algebra must disappear
//! from these operations. Keep raw controls in the same codegen unit.
extern crate alloc;

use alloc::vec::Vec;
use sety::{
    Quantity, Rate,
    unit::{Bit, Byte, Per, Product, Second},
};

#[sety::quantity(unit = Byte, repr = unsigned_int)]
pub struct Size<T>(T);

#[sety::byte_string]
pub struct Field<S: ?Sized = Vec<u8>>(S);

#[unsafe(no_mangle)]
pub fn view_control(data: &[u8]) -> &[u8] {
    data
}

#[unsafe(no_mangle)]
pub fn view_typed(data: &[u8]) -> &Field<[u8]> {
    Field::from_bytes(data)
}

#[unsafe(no_mangle)]
pub fn length_control(data: &Vec<u8>) -> usize {
    data.len()
}

#[unsafe(no_mangle)]
pub fn length_typed(data: &Field) -> usize {
    data.byte_count().raw()
}

#[unsafe(no_mangle)]
pub fn recover_control(data: Vec<u8>) -> Vec<u8> {
    data
}

#[unsafe(no_mangle)]
pub fn recover_typed(data: Field) -> Vec<u8> {
    data.into_storage()
}

#[unsafe(no_mangle)]
pub fn cast_control(x: u16) -> usize {
    x.into()
}

#[unsafe(no_mangle)]
pub fn cast_typed(x: Size<u16>) -> Size<usize> {
    x.into()
}

#[unsafe(no_mangle)]
pub fn check_control(x: u64) -> Result<u32, sety::Error> {
    x.try_into().map_err(|_| sety::Error::Overflow)
}

#[unsafe(no_mangle)]
pub fn check_typed(x: Size<u64>) -> Result<Size<u32>, sety::Error> {
    x.try_into()
}

#[unsafe(no_mangle)]
pub fn compose_control(x: u64, y: u64) -> Option<u64> {
    x.checked_mul(y)
}

#[unsafe(no_mangle)]
pub fn compose_typed(
    x: Rate<Byte, Second, u64>,
    y: Rate<Second, Bit, u64>,
) -> Option<Rate<Byte, Bit, u64>> {
    x.checked_compose(y)
}

#[unsafe(no_mangle)]
pub fn product_control(x: u64, y: u64) -> Option<u64> {
    x.checked_mul(y)
}

#[unsafe(no_mangle)]
pub fn product_typed(
    x: Quantity<Byte, u64>,
    y: Quantity<Second, u64>,
) -> Option<Quantity<Product<Byte, Second>, u64>> {
    x.checked_product(y)
}

#[unsafe(no_mangle)]
pub fn cancel_control(x: u64) -> u64 {
    x
}

#[unsafe(no_mangle)]
pub fn cancel_typed(x: Rate<Byte, Second, u64>) -> Quantity<Per<Byte, Second>, u64> {
    x.into_quantity()
}
