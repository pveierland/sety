//! Compile this crate with only the target type arithmetic dependency.
#![no_std]
#![deny(unsafe_code)]
#![cfg_attr(sety_nightly, feature(const_trait_impl))]

#[path = "../../sety/src/core/mod.rs"]
mod core;

pub use core::*;

#[test]
fn generic_grid_and_checked_const_math() {
    use unit::{Bit, Byte, Kibi, One, Per, SameDimension};

    fn dimensionless<A: SameDimension<B>, B: Unit>() {
        fn check<U: Unit<Base = One>>() {}
        check::<Per<A, B>>();
    }

    dimensionless::<Byte, Bit>();
    const SIZE: Quantity<Byte, u32> = Quantity::<Kibi<Byte>, u16>::new(2).to();
    assert_eq!(SIZE.raw(), 2048);
    assert_eq!(SIZE.checked_add(Quantity::MAX), None);
}
