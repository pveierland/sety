//! Native atomic storage for integer quantities and positions.
//!
//! [Atomic] stores one [AtomicValue] in a [Native] integer word. The target
//! must support atomic operations at that width. Use [Atomic::new] at runtime
//! and [`sety::atomic!`](crate::atomic!) for a static initializer.
//!
//! # Reserving a byte range
//!
//! A successful [Atomic::try_fetch_add] returns the previous position, which
//! is the start of the reserved range. Overflow returns the observed position
//! without writing. This example uses relaxed ordering because the counter
//! only assigns offsets and does not publish the contents of the ranges.
//!
//! ```
//! # #[cfg(target_has_atomic = "32")]
//! # {
//! use core::sync::atomic::Ordering::Relaxed;
//! use sety::{
//!     Frame, Position, Quantity,
//!     atomic::Atomic,
//!     unit::{Bit, Byte},
//! };
//!
//! struct File;
//!
//! impl Frame for File {
//!     type Base = Bit;
//! }
//!
//! type Offset = Position<File, Byte, u32>;
//! type Bytes = Quantity<Byte, u32>;
//!
//! static NEXT: Atomic<Offset> = sety::atomic!(Offset::ORIGIN);
//!
//! let start = NEXT
//!     .try_fetch_add(Bytes::new(64), Relaxed, Relaxed)
//!     .unwrap();
//!
//! assert_eq!(start, Offset::ORIGIN);
//! assert_eq!(NEXT.load(Relaxed), Offset::new(64));
//! # }
//! ```
//!
//! Use [Atomic::wrapping_add] for modular arithmetic and
//! [Atomic::saturating_add] to clamp at the limits. Their `fetch` variants
//! return the previous value. [Atomic::update] and [Atomic::try_update]
//! may call their closure repeatedly under contention.
//!
//! # Displacement types
//!
//! An update takes the stored value's exact displacement. A position cannot
//! serve as its own displacement.
//!
//! ```compile_fail
//! # use sety::{Frame, Position, atomic::Atomic, unit::{Bit, Byte}};
//! # use core::sync::atomic::Ordering::Relaxed;
//! # struct File;
//! # impl Frame for File { type Base = Bit; }
//! # type Offset = Position<File, Byte, u32>;
//! let next = Atomic::new(Offset::ORIGIN);
//! let _ = next.try_fetch_add(Offset::new(1), Relaxed, Relaxed);
//! ```
//!
//! Equal widths do not make bits interchangeable with bytes.
//!
//! ```compile_fail
//! # use sety::{Quantity, atomic::Atomic, unit::{Bit, Byte}};
//! # use core::sync::atomic::Ordering::Relaxed;
//! let bytes = Atomic::new(Quantity::<Byte, u32>::ZERO);
//! bytes.wrapping_fetch_add(Quantity::<Bit, u32>::ONE, Relaxed);
//! ```
//!
//! A declared position requires its declared displacement, even if a core
//! quantity has the same unit and width.
//!
//! ```compile_fail,E0308
//! # #![cfg_attr(sety_nightly, feature(const_trait_impl))]
//! # use sety::{Quantity, atomic::Atomic, unit::Byte};
//! # use core::sync::atomic::Ordering::Relaxed;
//! #[sety::quantity(unit = Byte)]
//! struct Bytes(u32);
//! #[sety::position(frame = Self, delta = Bytes)]
//! struct Offset(u32);
//!
//! let next = Atomic::new(Offset::ORIGIN);
//! next.saturating_fetch_add(Quantity::<Byte, u32>::ONE, Relaxed);
//! ```
//!
//! # Eligible values
//!
//! A bare integer lacks a unit. Floating-point quantities, rates and spans
//! also fall outside the supported value types.
//!
//! ```compile_fail
//! let _ = sety::atomic::Atomic::new(0u32);
//! ```
//!
//! ```compile_fail
//! use sety::{Quantity, atomic::Atomic, unit::Byte};
//! let _ = Atomic::new(Quantity::<Byte, f32>::ZERO);
//! ```
//!
//! ```compile_fail
//! use sety::{Rate, atomic::Atomic, unit::{Byte, Second}};
//! let _ = Atomic::new(Rate::<Byte, Second, u32>::ZERO);
//! ```
//!
//! ```compile_fail
//! # use sety::{Frame, Position, Span, atomic::Atomic, unit::{Bit, Byte}};
//! # struct File;
//! # impl Frame for File { type Base = Bit; }
//! # type Offset = Position<File, Byte, u32>;
//! let _ = Atomic::new(Span::empty_at(Offset::ORIGIN));
//! ```
//!
//! [Native] is sealed. It covers supported 8-, 16-, 32-, 64-bit and
//! pointer-sized integers.
//!
//! ```compile_fail
//! struct Word(u32);
//! impl sety::atomic::Native for Word {}
//! ```
//!
//! ```compile_fail
//! use sety::{Quantity, atomic::Atomic, unit::Byte};
//! let _ = Atomic::new(Quantity::<Byte, u128>::ZERO);
//! ```
//!
//! The initializer macro enforces the same restrictions.
//!
//! ```compile_fail
//! let _ = sety::atomic!(0u32);
//! ```
//!
//! ```compile_fail
//! use sety::{Quantity, unit::Byte};
//! let _ = sety::atomic!(Quantity::<Byte, f32>::ZERO);
//! ```
//!
//! ```compile_fail
//! use sety::{Quantity, unit::Byte};
//! let _ = sety::atomic!(Quantity::<Byte, u128>::ZERO);
//! ```
//!
//! # Sharing a cell
//!
//! Share a reference to the cell or load a snapshot. The cell itself
//! implements neither `Clone` nor `Copy`.
//!
//! ```compile_fail
//! # use sety::{Quantity, atomic::Atomic, unit::Byte};
//! let total = Atomic::new(Quantity::<Byte, u32>::ZERO);
//! let _ = total.clone();
//! ```
//!
//! ```compile_fail
//! # use sety::{Quantity, atomic::Atomic, unit::Byte};
//! let total = Atomic::new(Quantity::<Byte, u32>::ZERO);
//! let moved = total;
//! let _ = total.into_inner();
//! ```

mod cell;
mod native;

pub use cell::{Atomic, AtomicValue};
#[doc(hidden)]
pub use cell::{Initializer, from_native, initializer};
pub use native::Native;
