//! Typed measurements and coordinates for allocation-free Rust.
//!
//! A [Quantity] measures a displacement. A [Position] also identifies the
//! frame in which a coordinate is meaningful. A [Span] keeps two positions
//! ordered, and a [Rate] relates an amount to a count in another unit.
//!
//! Integer arithmetic checks the mathematical result after rounding. Use
//! [convert] for explicit changes of unit or representation. [index] lets a
//! position select an element while preserving the original coordinates of
//! a borrowed window.
//!
//! ```
//! use sety::{
//!     Quantity, Rounding,
//!     unit::{Byte, Kibi},
//! };
//!
//! type Bytes = Quantity<Byte, u64>;
//! type Blocks = Quantity<Kibi<Byte>, u32>;
//! let size = Bytes::new(1025);
//! let blocks: Blocks = size.try_round_to(Rounding::Ceil)?;
//! assert_eq!(blocks.raw(), 2);
//! assert_eq!(size.split::<Kibi<Byte>>().1, Bytes::ONE);
//! # Ok::<_, sety::Error>(())
//! ```
//!
//! Two byte coordinates with different origins require an explicit anchor.
//!
//! ```compile_fail
//! use sety::{Frame, Position, unit::{Bit, Byte}};
//! struct File;
//! struct Buffer;
//! impl Frame for File { type Base = Bit; }
//! impl Frame for Buffer { type Base = Bit; }
//! let file = Position::<File, Byte, u64>::new(100);
//! let buffer = Position::<Buffer, Byte, u64>::new(12);
//! let _ = file.checked_offset_from(buffer);
//! ```
//!
//! A total conversion needs enough space for every input, even at zero.
//!
//! ```compile_fail
//! use sety::{Quantity, unit::{Byte, Kibi}};
//! const BAD: Quantity<Byte, u16> = Quantity::<Kibi<Byte>, u8>::ZERO.to();
//! ```
//!
//! The default build includes all declaration macros, arithmetic, borrowed
//! strings and indexing. Enable `alloc` for owned strings and tables, `atomic`
//! for typed atomic cells, `serde` for serialization, or `zerocopy-0_8` for
//! native byte views.
//!
//! Place the sety attribute before derives and their helper attributes.
//! The quantity below counts commits. Only a position identifies a snapshot.
//!
//! ```
//! # #![cfg_attr(sety_nightly, feature(const_trait_impl))]
//! #[sety::quantity(unit = Self)]
//! struct Commits(u64);
//!
//! #[sety::position(frame = Self, delta = Commits)]
//! struct Generation(u64);
//!
//! let next = Generation::ORIGIN.checked_add(Commits::ONE).unwrap();
//!
//! assert_eq!(
//!     next.checked_distance_from(Generation::ORIGIN),
//!     Some(Commits::ONE)
//! );
//!
//! assert_eq!(Generation::MAX.checked_add(Commits::ONE), None);
//! ```
#![no_std]
#![deny(unsafe_code)]
#![warn(missing_docs)]
#![warn(clippy::std_instead_of_core, clippy::std_instead_of_alloc)]
#![cfg_attr(
    not(test),
    warn(
        clippy::panic_in_result_fn,
        clippy::let_underscore_must_use,
        clippy::unwrap_used
    )
)]
#![cfg_attr(sety_nightly, feature(const_trait_impl))]

#[cfg(feature = "alloc")]
extern crate alloc;

mod core;
#[deny(clippy::as_conversions, clippy::indexing_slicing)]
mod integrations;
mod macros;

#[cfg(feature = "atomic")]
#[deny(clippy::as_conversions, clippy::indexing_slicing)]
pub mod atomic;
#[deny(clippy::as_conversions, clippy::indexing_slicing)]
pub mod index;

pub use sety_macros::{byte_string, frame, position, prefix, quantity, rate, span, text, unit};

sety_macros::member_callbacks!();

/// Declare an order-independent set of primitive scalar representations.
#[macro_export]
macro_rules! type_set {
    ($($items:tt)*) => { $crate::__support::type_set!([$crate] $($items)*); };
}

#[doc(hidden)]
pub mod __support {
    pub use crate::core::__support::*;

    pub use crate::macros::bridge::*;
    #[cfg(feature = "alloc")]
    pub use alloc::{borrow::ToOwned, string::String, vec::Vec};
    pub use sety_macros::{ProjectString, fold, resume, type_set};
}

pub use crate::core::{
    BaseUnit, CoreSpan, CoreSpanOf, Difference, Displayed, Element, ElementUnit, Error, Float,
    Frame, Int, Label, Name, Numerator, Position, Prefix, Quantity, RangeExt, Rate, Ratio, ReprFor,
    Rounding, Scalar, SignedInt, SignedScalar, Span, Spelling, Symbol, SymbolText, Terms, Unit,
    UnsignedInt, Validate, WidensTo, convert, numerator, ops, prefix, span, unit, unwrap, value,
};
#[cfg(feature = "serde")]
pub use crate::integrations::serde;
