pub use producer::{Count as Bytes, Tick, Wire as Widths};

#[units::frame(of = Tick, crate_path = units)]
pub struct V;

#[units::position(frame = V, delta = Bytes<T>, repr = inherit, crate_path = units)]
pub struct Cursor<T>(T);
