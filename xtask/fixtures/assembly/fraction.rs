#![no_std]
use sety::Quantity;

// An odd divisor has no tie. Split the primitive control before scaling
// so the complete u128 domain is accepted.
#[unsafe(no_mangle)]
pub fn fraction_control(x: u128) -> u128 {
    (x / 3) * 2 + (x % 3 * 2 + 1) / 3
}

#[unsafe(no_mangle)]
pub fn fraction_typed(x: Quantity<sety::unit::Factor<2, 3>, u128>) -> u128 {
    let y: Quantity<sety::unit::One, u128> = x.total_round_to(sety::Rounding::NearestEven);
    y.raw()
}
