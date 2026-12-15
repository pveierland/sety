use ::zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

use crate::core::{Quantity, unit::Byte};

// Require these capabilities without adding an import path for them.
const _: fn() = || {
    fn check<T: KnownLayout + Immutable + IntoBytes + FromBytes>() {}
    check::<Quantity<Byte, u64>>();
};
