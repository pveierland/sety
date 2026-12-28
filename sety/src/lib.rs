//! Semantic types for Rust quantities, coordinates, spans, rates and strings.
//!
//! Start with the [guide](https://pveierland.github.io/sety/) or take the
//! [tour](https://pveierland.github.io/sety/tour.html). For your own fields,
//! use [`#[quantity]`](macro@quantity) and [`#[position]`](macro@position)
//! to give each role a distinct type with the layout of its scalar.
//! The unit and frame are checked at compile time.
//!
//! ```
//! # #![cfg_attr(sety_nightly, feature(const_trait_impl))]
//! #[sety::quantity(unit = sety::unit::Byte)]
//! struct ByteCount(u64);
//!
//! #[sety::position(frame = Self, delta = ByteCount)]
//! struct FileOffset(u64);
//!
//! let start = FileOffset::new(4096);
//! let end = start.checked_add(ByteCount::new(512));
//! assert_eq!(end, Some(FileOffset::new(4608)));
//! ```
//!
//! # Using the core types directly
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
//! # Reading unit signatures
//!
//! Rustdoc sometimes expands a unit alias into a long type beginning with
//! `Form`. This is how the compiler recognizes equivalent unit expressions.
//! Use the public names in [`unit`](mod@unit) in your own code. For example,
//! write `Per<Byte, Second>` for a transfer rate’s unit. You can use your
//! [own units](https://pveierland.github.io/sety/units.html) in the same expressions.
//!
//! # Declaring local types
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
//!
//! # Features
//!
//! Sety requires Rust 1.96 or newer. The default `no_std` build includes every
//! declaration macro, arithmetic, indexing, borrowed windows and string views.
//! Choose optional features independently. The documentation on docs.rs shows
//! all of them.
//!
//! | Feature | Adds |
//! | --- | --- |
//! | `alloc` | [Owned index tables](https://pveierland.github.io/sety/tables.html) and [string owners](https://pveierland.github.io/sety/strings.html) |
//! | `atomic` | [Atomic storage](https://pveierland.github.io/sety/atomic.html) at widths the target supports |
//! | `serde` | [Serialization, checked deserialization and field adapters](https://pveierland.github.io/sety/serde.html) |
//! | `zerocopy-0_8` | [Native byte views](https://pveierland.github.io/sety/zerocopy.html) for eligible core types |
#![no_std]
#![cfg_attr(docsrs, feature(doc_cfg), doc(auto_cfg(hide(sety_nightly))))]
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
///
/// Give multiple declarations the same choice of widths. Use [`ReprFor`]
/// to accept precisely the representations supported by a declaration.
///
/// ```
/// # #![cfg_attr(sety_nightly, feature(const_trait_impl))]
/// sety::type_set!(Wire = [u32, u64]);
///
/// #[sety::quantity(unit = sety::unit::Byte, repr = Wire)]
/// struct PayloadBytes<T = u32>(T);
///
/// fn payload<T: sety::ReprFor<PayloadBytes>>(n: T) -> PayloadBytes<T> {
///     PayloadBytes::new(n)
/// }
///
/// assert_eq!(payload(512u64).raw(), 512);
/// ```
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
