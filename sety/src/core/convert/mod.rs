//! Explicit conversions between values, preserving the destination's nominal
//! type.

mod dispatch;
mod grid;
mod pairs;
mod relations;
mod scale;

pub(crate) use scale::{Factor, InverseGrid, Projection, exact, factor, round};

pub use relations::*;
