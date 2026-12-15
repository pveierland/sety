//! Bind a slice to a position type and keep its coordinates through
//! subdivision.
//!
//! Use [SliceExt::indexed] when one step of the position counts one element
//! of the slice. The position's frame identifies the order of those elements.
//! For a parallel column, [Indexed::associate] lets you explicitly choose
//! the same keys. You must ensure that the two columns have the same order.
//!
//! # Looking up related rows
//!
//! Here a window of stations keeps its original row numbers, so each station
//! still selects the corresponding reading in the full column.
//!
//! ```
//! use sety::{
//!     Element, Frame, Position,
//!     index::{Indexed, SliceExt},
//! };
//!
//! struct Station(&'static str);
//! struct Route;
//!
//! impl Frame for Route {
//!     type Base = Element<Station>;
//! }
//!
//! type Stop = Position<Route, Element<Station>, usize>;
//!
//! let route = [Station("Port"), Station("Park"), Station("Hill")];
//! let stops = route.indexed::<Stop>();
//! let readings = Indexed::<Stop, _>::associate(&[18, 21, 16]);
//! assert_eq!(stops.len(), readings.len());
//!
//! let tail = stops.window(Stop::new(1)..).unwrap();
//! assert_eq!(tail.get(Stop::ORIGIN).map(|s| s.0), None);
//! assert_eq!(tail[Stop::new(1)].0, "Park");
//!
//! let mut pairs = tail
//!     .iter_enumerated()
//!     .map(|(i, station)| (station.0, readings[i]));
//!
//! assert_eq!(pairs.next(), Some(("Park", 21)));
//! assert_eq!(pairs.next(), Some(("Hill", 16)));
//! assert_eq!(pairs.next(), None);
//! ```
//!
//! A [Window] checks every selector against its own bounds. A range passed
//! to `get` or brackets returns an ordinary slice, whose first offset is zero.
//! Use `get` for a missing entry or invalid range. Brackets panic on either.
//! [IndexedMut] and [WindowMut] provide the corresponding writable views.
//! With the `alloc` feature, `IndexTable` owns a fixed number of entries.
//!
//! Shared views return references and iterators with the lifetime of the
//! original slice, so a temporary view can be used in a lookup. Mutable
//! views reborrow their entries. Use [IndexedMut::into_mut] or
//! [WindowMut::into_window] to transfer the original exclusive borrow.
//!
//! # Working with part of a larger collection
//!
//! Use [WindowMut::try_at] when only a portion of the collection is in
//! memory. Both halves of a split keep their original coordinates.
//!
//! ```
//! use sety::{
//!     Frame, Position,
//!     index::WindowMut,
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
//!
//! let mut bytes = [0; 4];
//! let mut page = WindowMut::try_at(Offset::new(4096), &mut bytes)?;
//! let (mut left, mut right) = page.split_at_mut(Offset::new(4098)).unwrap();
//! left[Offset::new(4097)] = 1;
//! right[Offset::new(4098)] = 2;
//! assert_eq!(bytes, [0, 1, 2, 0]);
//! # Ok::<_, sety::Error>(())
//! ```
//!
//! # Binding a model
//!
//! A natural binding requires the element type named by the unit, even
//! when the slice is empty.
//!
//! ```compile_fail
//! use sety::{Element, Frame, Position, index::SliceExt};
//! struct Route;
//! impl Frame for Route { type Base = Element<u16>; }
//! type Stop = Position<Route, Element<u16>, usize>;
//! let readings: [u32; 0] = [];
//! let _ = readings.indexed::<Stop>();
//! ```
//!
//! Storage requires unsigned positions. A signed position can implement
//! [SliceKey] without qualifying as the key of a view.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! type SignedStop = Position<Route, Element<u16>, i32>;
//! let _ = [10u16].try_indexed::<SignedStop>();
//! ```
//!
//! For a fixed-width position use [SliceExt::try_indexed]. The exclusive
//! end must fit, even when every individual index would fit.
//!
//! ```
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! type SmallStop = Position<Route, Element<u16>, u8>;
//!
//! let rows = [0u16; 256];
//!
//! assert_eq!(
//!     rows[..255].try_indexed::<SmallStop>().unwrap().end().raw(),
//!     255
//! );
//!
//! assert!(matches!(
//!     rows.try_indexed::<SmallStop>(),
//!     Err(sety::Error::Overflow)
//! ));
//! ```
//!
//! Even a short slice requires the checked constructor for a fixed width.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! type SmallStop = Position<Route, Element<u16>, u8>;
//! let _ = [10u16].indexed::<SmallStop>();
//! ```
//!
//! # Selecting entries
//!
//! A view takes the exact position type it was bound to. A raw offset
//! cannot index the view.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops[0usize];
//! ```
//!
//! A count measures a displacement. Add it to a position before lookup.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops.get(stops.len());
//! ```
//!
//! A different frame can place the same rows in a different order.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! struct Search;
//! impl Frame for Search { type Base = Element<u16>; }
//! type Hit = Position<Search, Element<u16>, usize>;
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops.get(Hit::ORIGIN);
//! ```
//!
//! The width is part of the key. Convert it explicitly before lookup.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! type SmallStop = Position<Route, Element<u16>, u8>;
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops.get(SmallStop::ORIGIN);
//! ```
//!
//! Ranges use an exclusive end. A window accepts a range or span, while a
//! single position selects an element.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops.get(..=Stop::ORIGIN);
//! ```
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops.window(Stop::ORIGIN);
//! ```
//!
//! Binding a view leaves the raw slice's indexing rules unchanged.
//! A local position or span can opt into direct brackets using
//! `index(element = T)`.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! let rows: &[u16] = &[10];
//! let _ = rows[Stop::ORIGIN];
//! ```
//!
//! A locally declared position and its core representation share a frame,
//! unit and width. A view bound to the local type still rejects its core.
//!
//! ```compile_fail,E0277
//! # #![cfg_attr(sety_nightly, feature(const_trait_impl))]
//! use sety::{Element, Quantity, index::SliceExt};
//!
//! #[sety::position(frame = Self, delta = Quantity<Element<u16>, usize>)]
//! struct Stop(usize);
//!
//! let stops = [10u16].indexed::<Stop>();
//! let _ = stops.get(Stop::ORIGIN.into_core());
//! ```
//!
//! # Exclusive access
//!
//! A writable window borrows its parent exclusively until its last use.
//!
//! ```compile_fail
//! # use sety::{Element, Frame, Position, index::SliceExt};
//! # struct Route;
//! # impl Frame for Route { type Base = Element<u16>; }
//! # type Stop = Position<Route, Element<u16>, usize>;
//! let mut rows = [10u16, 20];
//! let mut stops = rows.indexed_mut::<Stop>();
//! let mut first = stops.window_mut(..Stop::new(1)).unwrap();
//! stops[Stop::ORIGIN] = 30;
//! first[Stop::ORIGIN] = 40;
//! ```

mod borrowed;
mod iter;
mod key;
mod storage;
#[cfg(feature = "alloc")]
mod table;
mod window;

pub use borrowed::{Indexed, IndexedMut, SliceExt};
pub use iter::Indices;
pub use key::SliceKey;
#[doc(hidden)]
pub use key::{native_point, native_span, span_key};
#[cfg(feature = "alloc")]
pub use table::{IndexTable, TableError};
pub use window::{Window, WindowMut};
