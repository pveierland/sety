mod composition;
mod conditional;
mod difference;
mod duration;
mod error;
mod float;
mod fmt;
mod markers;
mod ranges;
mod rate;
mod ratio;
mod storage;

pub(crate) mod scalar;
pub(crate) mod widths;

pub mod convert;
pub mod ops;
pub mod span;
pub mod value;

pub(crate) use scalar::seal;

pub use difference::Difference;
pub use error::{Error, Validate, unwrap};
pub use markers::*;
pub use ranges::RangeExt;
pub use ratio::*;
pub use scalar::{
    Float, Int, Rounding, Scalar, SignedInt, SignedScalar, UnsignedInt, WidensTo,
    membership::ReprFor,
};
pub use span::typed::Span;
pub use storage::*;

// Implementation paths needed by declarations in downstream crates.
// Keep all host macros outside the standalone target core.
#[doc(hidden)]
pub mod __support {
    pub use super::{
        markers::support::*,
        scalar::{
            Profile,
            membership::{
                Absent, Accepts, Floats, Integers, No8, No16, No32, No64, No128, NoPointer, Pass,
                Present, Selector, Set, Signed, Unsigned, Width,
            },
        },
    };

    // Keep generated scalar casts to a single Result mapping. Rebuilding
    // both a core and a nominal Result can retain two tag tests under -Os.
    #[inline(always)]
    pub const fn cast_scalar<T: crate::Int, S: crate::Int>(x: T) -> Result<S, crate::Error> {
        crate::core::scalar::cast(x)
    }
}
