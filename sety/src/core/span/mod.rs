//! Double-ended traversal of positions and fixed-size partitions.

mod iter;
mod ops;
pub(super) mod typed;

pub use iter::{Chunks, Iter};
